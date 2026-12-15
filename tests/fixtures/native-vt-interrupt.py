"""Local ConPTY client with an interruptible task and a persistent composer."""
import ctypes
import msvcrt
import os


def write(data):
    os.write(1, data)


def run():
    write(f"VT-READY pid={os.getpid()}\r\n".encode("ascii"))
    draft = bytearray()
    active = False
    cancellations = 0
    while key := os.read(0, 1):
        if active:
            if key != b"\x03":
                raise ValueError(f"expected ETX, received {key.hex()}")
            cancellations += 1
            active = False
            write(f"\x1b[?1049l\x1b[?1lVT-ETX-{cancellations}\r\n".encode("ascii"))
        elif key == b"\r":
            if draft == b"exit":
                return
            if draft == b"run":
                active = True
                write(b"\x1b[?1049h\x1b[?1hVT-ACTIVE\r\n")
            else:
                write(b"VT-COMPOSER-" + draft.hex().encode("ascii") + b"\r\n")
            draft.clear()
        else:
            if len(draft) == 128 or key == b"\x03":
                raise ValueError("invalid input in the idle composer")
            draft.extend(key)
    raise EOFError("input closed before exit")


def main():
    kernel = ctypes.WinDLL("kernel32", use_last_error=True)
    kernel.GetStdHandle.argtypes = [ctypes.c_uint32]
    kernel.GetStdHandle.restype = ctypes.c_void_p
    kernel.SetConsoleMode.argtypes = [ctypes.c_void_p, ctypes.c_uint32]
    kernel.GetConsoleMode.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_uint32)]
    handles = [kernel.GetStdHandle(-10), kernel.GetStdHandle(-11)]
    modes = [ctypes.c_uint32(), ctypes.c_uint32()]
    for handle, mode in zip(handles, modes):
        if not kernel.GetConsoleMode(handle, ctypes.byref(mode)):
            raise ctypes.WinError(ctypes.get_last_error())
    input_cp = kernel.GetConsoleCP()
    try:
        # VT input with processed Ctrl+C disabled, as required to read ETX.
        if not kernel.SetConsoleMode(handles[0], 0x200) or not kernel.SetConsoleMode(handles[1], 0x7):
            raise ctypes.WinError(ctypes.get_last_error())
        if not kernel.SetConsoleCP(65001):
            raise ctypes.WinError(ctypes.get_last_error())
        msvcrt.setmode(0, os.O_BINARY)
        msvcrt.setmode(1, os.O_BINARY)
        run()
    finally:
        for handle, mode in zip(handles, modes):
            kernel.SetConsoleMode(handle, mode)
        kernel.SetConsoleCP(input_cp)


if __name__ == "__main__":
    main()
