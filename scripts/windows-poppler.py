"""Build the private Poppler tree at packaging time only. No installer network access."""
from concurrent.futures import ThreadPoolExecutor
import hashlib
import json
import os
from pathlib import Path, PurePosixPath
import shutil
import subprocess
import tarfile
import tempfile

LOCK = Path(__file__).resolve().parents[1] / 'packaging/windows/poppler.lock.json'
REQUIRED = {'pdfinfo.exe', 'pdftocairo.exe', 'pdftotext.exe'}


def digest(file):
    with file.open('rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest()


def fetch(cache, folder, name, expected):
    if not name.startswith('mingw-w64-') or '/' in name or '\\' in name or ':' in name:
        raise ValueError('Invalid MSYS2 archive name')
    path = cache / name
    if not path.exists():
        for host in ('repo.msys2.org', 'mirror.msys2.org', 'mirror.clarkson.edu/msys2', 'mirror.freedif.org/msys2'):
            result = subprocess.run(['curl.exe' if os.name == 'nt' else 'curl', '-qfsSL',
                                     '--proto', '=https', '--retry', '2', '--max-time', '240',
                                     '-o', path, f'https://{host}/mingw/{folder}/{name}'])
            if result.returncode == 0:
                break
        result.check_returncode()
    if digest(path) != expected:
        raise ValueError(f'MSYS2 archive checksum mismatch: {name}')
    return path


def copy_entry(archive, member, root, relative):
    # Never extract an archive path, ownership, link or permission directly.
    parts = PurePosixPath(relative).parts
    if not parts or '..' in parts or relative.startswith('/') or '\\' in relative or ':' in relative:
        raise ValueError(f'Unsafe package member: {relative}')
    target = root.joinpath(*parts)
    target.parent.mkdir(parents=True, exist_ok=True)
    with archive.extractfile(member) as src, target.open('xb') as dst:
        shutil.copyfileobj(src, dst)


def unpack(path, entry, root, source=False):
    # 7-Zip on Windows and zstd on Linux also work with Python before 3.14.
    cmd = ['7z.exe', 'x', '-so'] if os.name == 'nt' else ['zstd', '-dc']
    with tempfile.TemporaryFile() as raw:
        subprocess.run([*cmd, path], stdout=raw, check=True)
        raw.seek(0)
        with tarfile.open(fileobj=raw, mode='r:') as archive:
            if source:
                # These two binary packages omit their upstream licence files.
                member = entry['upstream']
                with archive.extractfile(member) as data, tarfile.open(fileobj=data) as upstream:
                    for name in entry['notices']:
                        copy_entry(upstream, name, root, 'share/licenses/' + name)
                return
            needed = set(entry['files'])
            for item in archive.getmembers():
                if item.isdir():
                    continue
                if item.name in needed:
                    needed.remove(item.name)
                elif not item.name.startswith(('ucrt64/share/licenses/', 'ucrt64/share/poppler/',
                                               'ucrt64/etc/fonts/', 'ucrt64/share/fontconfig/')):
                    continue
                copy_entry(archive, item, root, item.name.removeprefix('ucrt64/'))
            if needed:
                raise ValueError(f'Missing Poppler runtime files: {sorted(needed)}')


def tree_hash(root):
    record = hashlib.sha256()
    for name in sorted(p.relative_to(root).as_posix() for p in root.rglob('*') if p.is_file()):
        record.update(f'{digest(root / name)}  {name}\n'.encode())
    return record.hexdigest()


def assemble(root, cache, packages):
    def download(entry):
        fetch(cache, 'ucrt64', entry['file'], entry['sha256'])
        if 'sourceSha256' in entry:
            fetch(cache, 'sources', entry['source'], entry['sourceSha256'])

    with ThreadPoolExecutor(6) as pool:
        list(pool.map(download, packages.values()))
    root.mkdir(parents=True)
    (root / 'sources').mkdir()
    for entry in packages.values():
        unpack(cache / entry['file'], entry, root)
        if 'sourceSha256' in entry:
            source = cache / entry['source']
            if 'upstream' in entry:
                unpack(source, entry, root, source=True)
            shutil.copyfile(source, root / 'sources' / source.name)
    if {p.name for p in (root / 'bin').glob('*.exe')} != REQUIRED:
        raise ValueError('Incorrect Poppler command set')
    (root / 'packages.json').write_bytes((json.dumps(packages, indent=2, sort_keys=True) + '\n').encode())
    manifest = LOCK.with_name('poppler.manifest').read_text(encoding='utf-8')
    (root / 'poppler.manifest').write_bytes(manifest.encode())
    (root / 'README.txt').write_bytes(
        b'Poppler for Omuse - separate command-line programs from MSYS2 UCRT64.\r\n'
        b'Omuse changed only the three EXE manifests on 2026-12-30 for UTF-8 paths.\r\n'
        b'To apply this change to each rebuilt tool from a Windows SDK command prompt:\r\n'
        b'mt.exe -manifest poppler.manifest -outputresource:bin\\TOOL.exe;#1\r\n'
        b'Poppler is free software under the GNU GPL version 2 or later, without warranty.\r\n'
        b'See share/licenses for terms and attribution for Poppler and its dependencies.\r\n'
        b'Sources including build recipes and patches are in sources (tar.zst archives).\r\n'
        b'Use MSYS2 makepkg-mingw with the respective PKGBUILD to rebuild.\r\n'
        b'packages.json lists exact packages, licences and SHA-256 hashes. Archives:\r\n'
        b'https://repo.msys2.org/mingw/ucrt64/ and https://repo.msys2.org/mingw/sources/\r\n'
        b'This software is based in part on the work of the Independent JPEG Group.\r\n')


def enable_utf8(root):
    # Poppler uses GetModuleFileNameA to locate its data. Without UTF-8 the
    # MSYS2 helpers abort in paths such as "Installed Omuse - café".
    sdk = Path(os.environ['ProgramFiles(x86)']) / 'Windows Kits/10/bin'
    tools = sorted(sdk.glob('10.*/x64/mt.exe'))
    if not tools:
        raise ValueError('Windows SDK manifest tool (x64 mt.exe) required for packaging')
    for name in sorted(REQUIRED):
        subprocess.run([tools[-1], '-nologo', '-manifest', root / 'poppler.manifest',
                        f'-outputresource:{root / "bin" / name};#1'], check=True)


def stage(payload):
    lock = json.loads(LOCK.read_bytes())
    with tempfile.TemporaryDirectory(dir=payload.parent) as work:
        root = Path(work) / 'poppler'
        assemble(root, Path(work), lock['packages'])
        if tree_hash(root) != lock['treeSha256']:
            raise ValueError('Poppler payload differs from the reviewed tree')
        if os.name == 'nt':
            enable_utf8(root)
        target = payload / 'tools' / 'poppler'
        target.parent.mkdir(exist_ok=True)
        root.rename(target)
