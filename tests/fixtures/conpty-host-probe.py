"""Direct Windows API host probe for the G0 evidence, independent of Rust/GPUI."""
import ctypes as c
from ctypes import wintypes as w
import os
from pathlib import Path
import subprocess
import threading
import time

k = c.WinDLL("kernel32", use_last_error=True)

class Coord(c.Structure):
    _fields_ = [("x", c.c_short), ("y", c.c_short)]

class Startup(c.Structure):
    _fields_ = [
        ("cb", w.DWORD), ("reserved", w.LPWSTR), ("desktop", w.LPWSTR),
        ("title", w.LPWSTR), ("x", w.DWORD), ("y", w.DWORD),
        ("xSize", w.DWORD), ("ySize", w.DWORD), ("xCount", w.DWORD),
        ("yCount", w.DWORD), ("fill", w.DWORD), ("flags", w.DWORD),
        ("show", w.WORD), ("reserved2Size", w.WORD), ("reserved2", c.c_void_p),
        ("stdin", w.HANDLE), ("stdout", w.HANDLE), ("stderr", w.HANDLE),
    ]

class StartupEx(c.Structure):
    _fields_ = [("startup", Startup), ("attributes", c.c_void_p)]

class Child(c.Structure):
    _fields_ = [("process", w.HANDLE), ("thread", w.HANDLE), ("pid", w.DWORD), ("tid", w.DWORD)]

def api(name, restype, *args):
    fn = getattr(k, name)
    fn.restype = restype
    fn.argtypes = args
    return fn

handle = w.HANDLE
ph = c.POINTER(handle)
pd = c.POINTER(w.DWORD)
ps = c.POINTER(c.c_size_t)
pointer = c.c_void_p
pipe = api("CreatePipe", w.BOOL, ph, ph, pointer, w.DWORD)
create_pty = api("CreatePseudoConsole", c.c_long, Coord, handle, handle, w.DWORD, ph)
resize = api("ResizePseudoConsole", c.c_long, handle, Coord)
close_pty = api("ClosePseudoConsole", None, handle)
init = api("InitializeProcThreadAttributeList", w.BOOL, pointer, w.DWORD, w.DWORD, ps)
update = api("UpdateProcThreadAttribute", w.BOOL, pointer, w.DWORD, c.c_size_t, pointer,
             c.c_size_t, pointer, ps)
delete = api("DeleteProcThreadAttributeList", None, pointer)
spawn = api("CreateProcessW", w.BOOL, w.LPCWSTR, w.LPWSTR, pointer, pointer,
            w.BOOL, w.DWORD, pointer, w.LPCWSTR, c.POINTER(StartupEx), c.POINTER(Child))
read = api("ReadFile", w.BOOL, handle, pointer, w.DWORD, pd, pointer)
write = api("WriteFile", w.BOOL, handle, pointer, w.DWORD, pd, pointer)
close = api("CloseHandle", w.BOOL, handle)
wait = api("WaitForSingleObject", w.DWORD, handle, w.DWORD)
get_exit = api("GetExitCodeProcess", w.BOOL, handle, pd)
terminate = api("TerminateProcess", w.BOOL, handle, w.UINT)

def require(ok):
    if not ok:
        raise c.WinError(c.get_last_error())

class Pty:
    def __init__(self, path):
        cin, cout, self.writer, self.reader, self.pty = [handle() for _ in range(5)]
        require(pipe(c.byref(cin), c.byref(self.writer), None, 0))
        require(pipe(c.byref(self.reader), c.byref(cout), None, 0))
        if create_pty(Coord(100, 30), cin, cout, 0, c.byref(self.pty)) != 0:
            raise RuntimeError("CreatePseudoConsole failed")
        close(cin)
        close(cout)
        amount = c.c_size_t()
        init(None, 1, 0, c.byref(amount))
        attributes = c.create_string_buffer(amount.value)
        require(init(attributes, 1, 0, c.byref(amount)))
        require(update(attributes, 0, 0x20016, self.pty, c.sizeof(handle), None, None))
        info = StartupEx()
        info.startup.cb = c.sizeof(info)
        info.startup.flags = 0x100
        info.attributes = c.cast(attributes, pointer)
        self.child = Child()
        try:
            line = c.create_unicode_buffer(subprocess.list2cmdline([path, "-NoLogo", "-NoProfile"]))
            require(spawn(path, line, None, None, False, 0x80000, None, None, c.byref(info),
                          c.byref(self.child)))
        finally:
            delete(attributes)
        close(self.child.thread)
        self.output = bytearray()
        self.pump = threading.Thread(target=self._pump, daemon=True)
        self.pump.start()

    def _pump(self):
        buf = c.create_string_buffer(8192)
        count = w.DWORD()
        while read(self.reader, buf, len(buf), c.byref(count), None) and count.value:
            self.output.extend(buf.raw[:count.value])

    def send(self, command):
        data = command.encode()
        count = w.DWORD()
        require(write(self.writer, data, len(data), c.byref(count), None))
        assert count.value == len(data)

    def finish(self):
        assert wait(self.child.process, 10000) == 0
        code = w.DWORD()
        require(get_exit(self.child.process, c.byref(code)))
        return code.value

    def shutdown(self):
        close(self.writer)
        close_pty(self.pty)
        self.pump.join(3)
        close(self.reader)
        if wait(self.child.process, 0) == 258:
            terminate(self.child.process, 1)
            wait(self.child.process, 5000)
        close(self.child.process)

def observe(check):
    deadline = time.monotonic() + 15
    while time.monotonic() < deadline:
        if check():
            return
        time.sleep(0.01)
    raise TimeoutError("ConPTY output marker missing")

shell = str(Path(os.environ["SystemRoot"]) / "System32/WindowsPowerShell/v1.0/powershell.exe")
left = Pty(shell)
right = None
try:
    right = Pty(shell)
    assert left.child.pid != right.child.pid
    observe(lambda: b"PS " in left.output and b"PS " in right.output)
    assert resize(left.pty, Coord(93, 30)) == 0
    assert resize(right.pty, Coord(107, 30)) == 0
    left.send("'L'+'EFT:'+[Console]::WindowWidth\r")
    right.send("'R'+'IGHT:'+[Console]::WindowWidth\r")
    observe(lambda: b"LEFT:93" in left.output and b"RIGHT:107" in right.output)
    assert b"RIGHT:107" not in left.output
    assert b"LEFT:93" not in right.output
    left.send("exit 7\r")
    right.send("exit 9\r")
    assert left.finish() == 7 and right.finish() == 9
    print(f"PASS native ConPTY with simultaneous PowerShell PIDs {left.child.pid}/{right.child.pid}, "
          "input isolated, widths 93/107 and exit codes 7/9")
finally:
    left.shutdown()
    if right is not None:
        right.shutdown()
