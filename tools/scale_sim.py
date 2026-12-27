#!/usr/bin/env python3
"""Virtual scale for WP0.5: opens a pseudo-terminal and streams generic scale frames (NOT any real model's protocol).
Usage: python3 tools/scale_sim.py [--frames N]   -> prints the slave device path, then streams.
Linux/macOS only (uses pty). On Windows a virtual COM-port pair tool is needed (unverified, part of S-06)."""
import os, pty, sys, time
n = int(sys.argv[sys.argv.index("--frames") + 1]) if "--frames" in sys.argv else 20
master, slave = pty.openpty()
print(os.ttyname(slave), flush=True)
seq = [("US", 1200), ("US", 1260), ("ST", 1250), ("ST", 1250)]
for i in range(n):
    st, g = seq[i % len(seq)]
    os.write(master, f"{st},GS,{g/1000:7.3f} kg\r\n".encode()); time.sleep(0.02)
