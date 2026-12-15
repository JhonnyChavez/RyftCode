"""Local console client for the Windows ConPTY input integration test."""
import ctypes
import msvcrt
import os
import re
import sys


def main():
    kernel = ctypes.WinDLL("kernel32", use_last_error=True)
    get_handle = kernel.GetStdHandle
    get_handle.argtypes = [ctypes.c_uint32]
    get_handle.restype = ctypes.c_void_p
    set_mode = kernel.SetConsoleMode
    set_mode.argtypes = [ctypes.c_void_p, ctypes.c_uint32]
    set_mode.restype = ctypes.c_int
    get_mode = kernel.GetConsoleMode
    get_mode.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_uint32)]
    handles = [get_handle(-10), get_handle(-11)]
    modes = [ctypes.c_uint32(), ctypes.c_uint32()]
    for handle, mode in zip(handles, modes):
        if not get_mode(handle, ctypes.byref(mode)):
            raise ctypes.WinError(ctypes.get_last_error())
    input_cp, output_cp = kernel.GetConsoleCP(), kernel.GetConsoleOutputCP()
    try:
        probe(kernel, set_mode, handles)
    finally:
        for handle, mode in zip(handles, modes):
            set_mode(handle, mode)
        kernel.SetConsoleCP(input_cp)
        kernel.SetConsoleOutputCP(output_cp)


def probe(kernel, set_mode, handles):
    # Raw VT input, with Win32 mouse input enabled and quick edit disabled.
    if not set_mode(handles[0], 0x200 | 0x80 | 0x10):
        raise ctypes.WinError(ctypes.get_last_error())
    if not set_mode(handles[1], 0x7):
        raise ctypes.WinError(ctypes.get_last_error())
    if not kernel.SetConsoleCP(65001) or not kernel.SetConsoleOutputCP(65001):
        raise ctypes.WinError(ctypes.get_last_error())
    msvcrt.setmode(0, os.O_BINARY)
    msvcrt.setmode(1, os.O_BINARY)
    os.write(1, b"\x1b[?1002h\x1b[?1006h\x1b[?2004hVT-INPUT-READY\r\n")
    received = bytearray()
    try:
        while len(received) < 1024 and b"VT-END!" not in received and b"\x03" not in received:
            part = os.read(0, 256)
            if not part:
                break
            received.extend(part)
    finally:
        os.write(1, b"\x1b[?2004l\x1b[?1006l\x1b[?1002l")
    if "--manual" in sys.argv:
        paste = b"\x1b[200~" + "日本語\n第二行".encode() + b"\x1b[201~"
        press = re.search(rb"\x1b\[<0;\d+;\d+M", received) is not None
        drag = re.search(rb"\x1b\[<32;\d+;\d+M", received) is not None
        release = re.search(rb"\x1b\[<0;\d+;\d+m", received) is not None
        for name, ok in (("BRACKETED", paste in received), ("PRESS", press),
                         ("DRAG", drag), ("RELEASE", release)):
            os.write(1, f"VT-{name} {'PASS' if ok else 'FAIL'}\r\n".encode("ascii"))
    else:
        os.write(1, b"VT-INPUT-" + received.hex().encode("ascii") + b"\r\n")


if __name__ == "__main__":
    main()
