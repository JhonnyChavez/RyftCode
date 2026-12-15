"""Collect Win32 process samples and PresentMon ETW for opt-in RyftCode runs."""

import argparse
import collections
import csv
import ctypes as c
from ctypes import wintypes as w
import json
import math
import os
from pathlib import Path
import re
import subprocess
import time
import uuid


def distribution(values):
    values = sorted(values)
    if not values:
        return None
    rank = lambda p: round(values[math.ceil(p * len(values)) - 1], 3)
    return {"samples": len(values), "p50_ms": rank(.50), "p95_ms": rank(.95)}


def number(value):
    try:
        result = float(value)
        return result if math.isfinite(result) and result >= 0 else None
    except (ValueError, TypeError):
        return None


def parse_presentmon(path, pid, start, end, frequency, keyboard):
    if not path.exists():
        return {"status": "BLOCKED", "reason": "PresentMon did not emit a CSV"}
    frames = collections.defaultdict(list)
    total = 0
    dropped = 0
    with path.open(encoding="utf-8-sig", newline="") as source:
        for row in csv.DictReader(source):
            if row.get("ProcessID") != str(pid):
                continue
            qpc = number(row.get("CPUStartQPC"))
            if qpc is None or not start <= qpc <= end:
                continue
            total += 1
            latency = number(row.get("DisplayLatency"))
            if latency is None or number(row.get("DisplayedTime")) is None:
                dropped += 1
                continue
            display = qpc / frequency * 1000 + latency
            if display <= end / frequency * 1000:
                frames[row["SwapChainAddress"]].append((display, row))
    if not frames:
        return {"status": "BLOCKED", "reason": "No ETW frames with tracked display", "rows": total}
    swap, rows = max(frames.items(), key=lambda item: len(item[1]))
    rows.sort(key=lambda item: item[0])
    intervals = [b[0] - a[0] for a, b in zip(rows, rows[1:]) if b[0] > a[0]]
    input_samples = []
    if keyboard:
        for _, row in rows:
            if (number(row.get("MsClickToPhotonLatency")) or 0) != 0:
                continue
            latency = number(row.get("MsAllInputToPhotonLatency"))
            if latency is not None and latency > 0:
                input_samples.append(latency)
    return {
        "status": "PASS" if intervals else "NOT TESTED",
        "swapchain": swap,
        "pid_rows": total,
        "pid_untracked_or_dropped_rows": dropped,
        "displayed_frames": len(rows),
        "display_fps": round(1000 * len(intervals) / sum(intervals), 2) if intervals else None,
        "display_intervals": distribution(intervals),
        "etw_input_to_display": distribution(input_samples),
        "keyboard_status": "PASS" if len(input_samples) >= 20 else "NOT TESTED",
    }


class Memory(c.Structure):
    _fields_ = [("cb", w.DWORD), ("faults", w.DWORD)] + [
        (name, c.c_size_t)
        for name in ("peak_ws", "ws", "peak_paged", "paged", "peak_nonpaged",
                     "nonpaged", "pagefile", "peak_pagefile", "private")
    ]


class Win32:
    def __init__(self):
        self.kernel = c.WinDLL("kernel32", use_last_error=True)
        self.user = c.WinDLL("user32", use_last_error=True)
        self.callback = c.WINFUNCTYPE(w.BOOL, w.HWND, w.LPARAM)
        self.user.EnumWindows.argtypes = [self.callback, w.LPARAM]
        self.user.IsWindowVisible.argtypes = [w.HWND]
        self.user.GetWindowThreadProcessId.argtypes = [w.HWND, c.POINTER(w.DWORD)]
        self.kernel.OpenProcess.argtypes = [w.DWORD, w.BOOL, w.DWORD]
        self.kernel.OpenProcess.restype = w.HANDLE
        self.kernel.CloseHandle.argtypes = [w.HANDLE]
        self.kernel.K32GetProcessMemoryInfo.argtypes = [w.HANDLE, c.POINTER(Memory), w.DWORD]
        self.kernel.GetProcessTimes.argtypes = [w.HANDLE] + [c.POINTER(w.FILETIME)] * 4
        counter = c.c_longlong()
        self.kernel.QueryPerformanceFrequency(c.byref(counter))
        self.frequency = counter.value

    def qpc(self):
        counter = c.c_longlong()
        self.kernel.QueryPerformanceCounter(c.byref(counter))
        return counter.value

    def visible(self, pid):
        seen = []

        @self.callback
        def collect(hwnd, unused):
            owner = w.DWORD()
            self.user.GetWindowThreadProcessId(hwnd, c.byref(owner))
            if owner.value == pid and self.user.IsWindowVisible(hwnd):
                seen.append(hwnd)
                return False
            return True

        self.user.EnumWindows(collect, 0)
        return bool(seen)

    def process(self, pid):
        handle = self.kernel.OpenProcess(0x1000, False, pid)
        if not handle:
            raise c.WinError(c.get_last_error())
        try:
            mem = Memory()
            mem.cb = c.sizeof(mem)
            if not self.kernel.K32GetProcessMemoryInfo(handle, c.byref(mem), mem.cb):
                raise c.WinError(c.get_last_error())
            creation, exit_time, kernel, user = [w.FILETIME() for _ in range(4)]
            if not self.kernel.GetProcessTimes(handle, c.byref(creation), c.byref(exit_time),
                                               c.byref(kernel), c.byref(user)):
                raise c.WinError(c.get_last_error())
            cpu = sum((t.dwHighDateTime << 32) | t.dwLowDateTime for t in (kernel, user)) / 1e7
            return {"pid": pid, "private_mib": round(mem.private / 2**20, 2),
                    "working_set_mib": round(mem.ws / 2**20, 2), "cpu_seconds": cpu}
        finally:
            self.kernel.CloseHandle(handle)


class PdhValue(c.Structure):
    _fields_ = [("status", w.DWORD), ("value", c.c_longlong)]


class PdhItem(c.Structure):
    _fields_ = [("name", w.LPWSTR), ("counter", PdhValue)]


def gpu_memory(pid):
    pdh = c.WinDLL("pdh")
    pdh.PdhOpenQueryW.argtypes = [w.LPCWSTR, c.c_size_t, c.POINTER(w.HANDLE)]
    pdh.PdhAddEnglishCounterW.argtypes = [w.HANDLE, w.LPCWSTR, c.c_size_t, c.POINTER(w.HANDLE)]
    pdh.PdhCollectQueryData.argtypes = [w.HANDLE]
    pdh.PdhCloseQuery.argtypes = [w.HANDLE]
    pdh.PdhGetFormattedCounterArrayW.argtypes = [
        w.HANDLE, w.DWORD, c.POINTER(w.DWORD), c.POINTER(w.DWORD), c.c_void_p]
    query = w.HANDLE()
    status = pdh.PdhOpenQueryW(None, 0, c.byref(query))
    if status:
        return {"status": "BLOCKED", "pdh_status": hex(status & 0xffffffff)}
    try:
        counters = {}
        for scope in ("Dedicated", "Shared"):
            counter = w.HANDLE()
            status = pdh.PdhAddEnglishCounterW(
                query, fr"\GPU Process Memory(*)\{scope} Usage", 0, c.byref(counter))
            if status:
                return {"status": "BLOCKED", "counter": scope, "pdh_status": hex(status & 0xffffffff)}
            counters[scope] = counter
        status = pdh.PdhCollectQueryData(query)
        if status:
            return {"status": "BLOCKED", "pdh_status": hex(status & 0xffffffff)}
        result = {}
        for scope, counter in counters.items():
            size, count = w.DWORD(), w.DWORD()
            pdh.PdhGetFormattedCounterArrayW(counter, 0x400, c.byref(size), c.byref(count), None)
            if not size.value:
                return {"status": "BLOCKED", "reason": f"No {scope} instances"}
            buffer = c.create_string_buffer(size.value)
            status = pdh.PdhGetFormattedCounterArrayW(
                counter, 0x400, c.byref(size), c.byref(count), buffer)
            if status:
                return {"status": "BLOCKED", "pdh_status": hex(status & 0xffffffff)}
            items = (PdhItem * count.value).from_buffer(buffer)
            values = [item.counter.value for item in items
                      if item.name.startswith(f"pid_{pid}_") and item.counter.status in (0, 1)]
            if not values:
                return {"status": "BLOCKED", "reason": f"No {scope} instance for application PID"}
            result[f"{scope.lower()}_mib"] = round(sum(values) / 2**20, 2)
        return {"status": "PASS", **result}
    finally:
        pdh.PdhCloseQuery(query)


def measure(args):
    out = args.output
    out.mkdir(parents=True, exist_ok=False)
    win = Win32()
    trace = None
    phases = {}
    sample_a = sample_b = gpu = None
    qpc_a = qpc_b = None
    visible = None
    child_pids = None
    cmd = [str(args.exe.resolve()), "--g0-measure", str(args.sessions)]
    if args.keyboard:
        cmd.append("--keyboard")
    with (out / "application.txt").open("w", encoding="utf-8") as log, (out / "presentmon.txt").open("w", encoding="utf-8") as etw:
        start = win.qpc()
        app = subprocess.Popen(cmd, stdout=log, stderr=subprocess.STDOUT)
        try:
            if args.presentmon:
                trace = subprocess.Popen([
                    str(args.presentmon.resolve()), "--process_id", str(app.pid),
                    "--session_name", f"ryftcode-g0-{uuid.uuid4().hex[:12]}", "--output_file",
                    str((out / "presentmon.csv").resolve()), "--qpc_time", "--v2_metrics",
                    "--no_console_stats", "--terminate_on_proc_exit", "--timed", "50",
                    "--terminate_after_timed",
                ], stdout=etw, stderr=subprocess.STDOUT, creationflags=subprocess.CREATE_NO_WINDOW)
            deadline = time.monotonic() + 53
            while app.poll() is None and time.monotonic() < deadline:
                if visible is None and win.visible(app.pid):
                    visible = (win.qpc() - start) * 1000 / win.frequency
                text = (out / "application.txt").read_text(encoding="utf-8", errors="replace")
                phases.update((name, int(qpc)) for name, qpc in re.findall(r"G0_PHASE (\w+) qpc=(\d+)", text))
                process_list = re.search(r"G0_PROCESSES count=\d+ pids=([0-9,]*)", text)
                if process_list and child_pids is None:
                    child_pids = [int(pid) for pid in process_list[1].split(",") if pid]
                    qpc_a = win.qpc()
                    sample_a = win.process(app.pid)
                if qpc_a and sample_b is None and win.qpc() - qpc_a >= 4 * win.frequency:
                    qpc_b = win.qpc()
                    sample_b = win.process(app.pid)
                    children = [win.process(pid) for pid in child_pids]
                    gpu = gpu_memory(app.pid)
                time.sleep(.025)
            if app.poll() is None:
                raise TimeoutError("RyftCode benchmark did not finish")
            if trace is not None:
                try:
                    trace.wait(timeout=max(1, deadline - time.monotonic()))
                except subprocess.TimeoutExpired:
                    etw.write("\nRyftCode collector: PresentMon did not terminate after its deadline.\n")
                    trace.kill()
                    trace.wait(timeout=5)
        finally:
            for job in (app, trace):
                if job is not None and job.poll() is None:
                    job.kill()
                    job.wait(timeout=5)
    text = (out / "application.txt").read_text(encoding="utf-8", errors="replace")
    phases.update((name, int(qpc)) for name, qpc in re.findall(r"G0_PHASE (\w+) qpc=(\d+)", text))
    lifecycle_pass = app.returncode == 0 and "G0_MEASURE_DONE ready=true workload_completed=true" in text
    phase_name = "keyboard" if args.keyboard else "load"
    presentation = {"status": "NOT TESTED", "reason": "No workload window"}
    if not args.presentmon:
        presentation = {"status": "NOT TESTED", "reason": "PresentMon was not requested"}
    elif phase_name in phases and phase_name + "_end" in phases:
        presentation = parse_presentmon(out / "presentmon.csv", app.pid, phases[phase_name],
                                        phases[phase_name + "_end"], win.frequency, args.keyboard)
    cores = os.cpu_count()
    elapsed = (qpc_b - qpc_a) / win.frequency if qpc_b is not None else None
    cpu = (sample_b["cpu_seconds"] - sample_a["cpu_seconds"]) / elapsed / cores * 100 if elapsed else None
    def startup(phase):
        return round((phases[phase] - start) * 1000 / win.frequency, 2) if phase in phases else None

    result = {
        "status": "PASS" if lifecycle_pass and sample_b and visible is not None else "FAIL",
        "sessions": args.sessions,
        "visible_panes": min(2, args.sessions),
        "startup_visible_ms": round(visible, 2) if visible is not None else None,
        "first_gpui_callback_ms": startup("first_callback"),
        "startup_prompts_in_grid_ms": startup("prompts") if args.sessions else None,
        "startup_terminal_roundtrip_ms": startup("interactive") if args.sessions else None,
        "app_idle": sample_b,
        "child_idle": children if sample_b else None,
        "idle_cpu_pct_host": round(cpu, 4) if cpu is not None else None,
        "idle_cpu_sample_seconds": round(elapsed, 3) if elapsed else None,
        "logical_cpus": cores,
        "gpu_memory": gpu,
        "presentation": presentation,
        "presentmon_exit": trace.returncode if trace else None,
    }
    rendered = json.dumps(result, indent=2)
    (out / "summary.json").write_text(rendered + "\n", encoding="utf-8")
    print(rendered)
    return result["status"] == "PASS"


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--exe", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--presentmon", type=Path)
    parser.add_argument("--sessions", type=int, choices=(0, 2, 4, 8, 20), default=2)
    parser.add_argument("--keyboard", action="store_true",
                        help="After startup, type in one of the sample shells for 25 seconds, without mouse clicks")
    args = parser.parse_args()
    if args.keyboard and (not args.presentmon or not args.sessions):
        parser.error("--keyboard requires PresentMon and at least two shells")
    raise SystemExit(0 if measure(args) else 1)
