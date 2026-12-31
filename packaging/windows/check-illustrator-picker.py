"""Use only the disposable hosted runner's Omuse process and its own dialogs."""
import ctypes as c
from ctypes import wintypes as w
from pathlib import Path
import os
import subprocess
import sys
import time

if sys.platform != 'win32' or os.environ.get('GITHUB_ACTIONS') != 'true':
    raise RuntimeError('Only run on a disposable Windows runner')

user = c.windll.user32
user.SetProcessDPIAware()
callback = c.WINFUNCTYPE(w.BOOL, w.HWND, w.LPARAM)
exe = Path(os.environ['OMUSE_TEST_EXE']).resolve(strict=True)
illustrator = len(sys.argv) == 2
root = Path(os.environ['RUNNER_TEMP']) / ('omuse-ai-picker' if illustrator else 'omuse-picker')
root.mkdir()
env = os.environ.copy()
env['PATH'] = str(Path(os.environ['SystemRoot']) / 'System32')
for key in ['XDG_DATA_HOME', 'XDG_CONFIG_HOME', 'XDG_STATE_HOME',
            'XDG_CACHE_HOME', 'APPDATA', 'LOCALAPPDATA']:
    (root / key).mkdir()
    env[key] = str(root / key)
sample = root / ('Picker sample.ai' if illustrator else 'Picker sample.png')
src = Path(sys.argv[1]) if illustrator else Path('rust/assets/omuse.png')
sample.write_bytes(src.read_bytes())


def title(hwnd):
    buf = c.create_unicode_buffer(512)
    user.GetWindowTextW(hwnd, buf, len(buf))
    return buf.value


def kind(hwnd):
    buf = c.create_unicode_buffer(256)
    user.GetClassNameW(hwnd, buf, len(buf))
    return buf.value


def windows(parent=None):
    result = []

    @callback
    def collect(hwnd, _):
        pid = w.DWORD()
        user.GetWindowThreadProcessId(hwnd, c.byref(pid))
        if pid.value == proc.pid and user.IsWindowVisible(hwnd):
            result.append(hwnd)
        return True
    if parent is None:
        user.EnumWindows(collect, 0)
    else:
        user.EnumChildWindows(parent, collect, 0)
    return result


def wait(find, seconds=12):
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        if proc.poll() is not None:
            raise RuntimeError('Editor exited unexpectedly')
        found = find()
        if found:
            return found
        time.sleep(.15)
    raise RuntimeError('Timed out. Omuse windows: ' + str([(kind(h), title(h)) for h in windows()]))


def click(x, y):
    pt = (round(y * scale) << 16) | round(x * scale)
    for message, button in [(0x200, 0), (0x201, 1), (0x202, 0)]:
        assert user.PostMessageW(main, message, button, pt)
        time.sleep(.17)
    time.sleep(.65)


def picker():
    return next((h for h in windows() if kind(h) == '#32770'), None)


def browse(offset, expected):
    click(width / 2 + offset, height / 2 - 10)
    dlg = wait(picker)
    wait(lambda: any(kind(h) == 'Edit' for h in windows(dlg)))
    print('Windows dialog:', title(dlg), flush=True)
    assert title(dlg) == expected
    return dlg


proc = subprocess.Popen([exe], env=env)
try:
    main = wait(lambda: next((h for h in windows() if title(h).endswith(' — Omuse')), None), 90)
    time.sleep(3)
    initial_title = title(main)
    scale = user.GetDpiForWindow(main) / 96
    user.ShowWindow(main, 9)
    user.SetWindowPos(main, 0, 0, 0, round(1030 * scale), round(740 * scale), 0x0040)
    time.sleep(2)
    rect = w.RECT()
    assert user.GetClientRect(main, c.byref(rect))
    width, height = rect.right / scale, rect.bottom / scale
    print('Client size', width, height, 'DPI scale', scale, flush=True)
    assert 960 <= width < 1080
    # Close the only document with the visible tab button in compact layout.
    click(100, 61)
    wait(lambda: title(main) == 'Omuse')
    assert proc.poll() is None
    print('Closed the last document and returned to Welcome', flush=True)
    # Open the file dialog from Welcome, then check both native pickers.
    click(width / 2 - 66, height / 2 + 26)
    folders = browse(130, 'Select Folder')
    user.PostMessageW(folders, 0x10, 0, 0)
    wait(lambda: not picker())
    time.sleep(1)
    files = browse(-130, 'Open')
    edits = [h for h in windows(files) if kind(h) == 'Edit']
    print('File entry controls', [user.GetDlgCtrlID(h) for h in edits], flush=True)
    edit = next((h for h in edits if user.GetDlgCtrlID(h) == 1001), edits[0])
    def set_path(path):
        assert user.SendMessageW(edit, 0x000C, 0, c.c_wchar_p(str(path)))
        user.PostMessageW(files, 0x111, 1, user.GetDlgItem(files, 1))

    set_path(root)
    time.sleep(2)
    # Confirm that the file appears in the shell listing, before typing its name.
    subprocess.run(['powershell.exe', '-NoProfile', '-NonInteractive', '-Command', """
        $ErrorActionPreference = 'Stop'
        Add-Type -AssemblyName UIAutomationClient
        Add-Type -AssemblyName UIAutomationTypes
        $dlg = [System.Windows.Automation.AutomationElement]::FromHandle([IntPtr]%d)
        $scope = [System.Windows.Automation.TreeScope]::Descendants
        $cond = [System.Windows.Automation.Condition]::TrueCondition
        $names = $dlg.FindAll($scope, $cond) | ForEach-Object { $_.Current.Name }
        if (-not ($names -like 'Picker sample*')) { throw 'Sample absent in the file list' }
        Write-Host "Sample visible in the native file list"
    """ % files], check=True, timeout=30)
    set_path(sample)
    wait(lambda: not picker())
    time.sleep(1)
    click(width / 2 + 230, height / 2 + 98)
    # Project::new names the first artboard Page 1. The title follows
    # the active artboard in a multi-page import and the filename in a PNG.
    expected_title = 'Page 1' if illustrator else 'Picker sample'
    wait(lambda: title(main) != initial_title and
         title(main).removeprefix('● ').split(' — Omuse')[0] == expected_title,
         seconds=60)
    assert src.read_bytes() == sample.read_bytes()
    print('Native file chooser opened', sample.suffix, 'in Omuse:', title(main), flush=True)
finally:
    if proc.poll() is None:
        proc.terminate()
        proc.wait(timeout=10)
