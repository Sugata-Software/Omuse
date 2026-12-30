"""Probe a disposable Windows runner's ability to open the actual RC1 gallery."""
from pathlib import Path
import json
import os
import subprocess
import sys
import time

if sys.platform != 'win32' or os.environ.get('CI') != 'true':
    raise RuntimeError('Requires a disposable Windows CI desktop')
root = Path(os.environ['RUNNER_TEMP']) / 'omuse-desktop'
root.mkdir()
env = dict(os.environ, OMUSE_NATIVE_WAIT='1', OMUSE_NATIVE_INSPECT_SECONDS='5',
           OMUSE_NATIVE_PANEL='templates', RUST_BACKTRACE='1')
for key in ['XDG_DATA_HOME', 'XDG_CONFIG_HOME', 'XDG_STATE_HOME', 'XDG_CACHE_HOME',
            'APPDATA', 'LOCALAPPDATA']:
    (root / key).mkdir()
    env[key] = str(root / key)
exe = Path('candidate/payload/omuse.exe').resolve(strict=True)
with (root / 'editor.log').open('w') as log:
    proc = subprocess.Popen([exe, '--ui-smoke', root], env=env, stdout=log, stderr=subprocess.STDOUT)
    try:
        deadline = time.monotonic() + 240
        while not (root / 'native-results.json').exists():
            if (root / 'native-error.txt').exists():
                raise RuntimeError((root / 'native-error.txt').read_text())
            if proc.poll() is not None or time.monotonic() > deadline:
                raise RuntimeError(f'Desktop probe stopped, exit code {proc.returncode}')
            if ((root / 'window-ready').exists() and (root / 'startup-dismissed.json').exists()
                    and not (root / 'start').exists()):
                (root / 'start').write_text('start')
            time.sleep(.1)
        result = json.loads((root / 'native-results.json').read_bytes())
        if result['status'] != 'passed' or len(result['checks']) < 24:
            raise RuntimeError(result)
        print('Native gallery and editor passed', result)
    finally:
        if proc.poll() is None:
            proc.terminate()
            proc.wait(timeout=10)
        print((root / 'editor.log').read_text(errors='replace')[-1800:])
