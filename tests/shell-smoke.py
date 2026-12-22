"""Start and close the actual QuickShelf executable in a Linux PTY."""
import fcntl
import os
from pathlib import Path
import pty
import select
import struct
import subprocess
import sys
import tempfile
import termios
import time

with tempfile.TemporaryDirectory() as directory:
    config = Path(directory) / "smoke.toml"
    config.write_text('''title = "QuickShelf smoke"
view = "root"
theme = "default"
width_percent = 100
height_percent = 100
show_header = true
show_footer = true
show_details = false
mouse = true
''')
    master, slave = pty.openpty()
    fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack("HHHH", 24, 80, 0, 0))
    env = dict(os.environ, TERM="xterm-256color", XDG_CONFIG_HOME=directory)
    process = subprocess.Popen([sys.argv[1], config], env=env, stdin=slave, stdout=slave, stderr=slave)
    os.close(slave)
    try:
        output = b""
        deadline = time.monotonic() + 8
        while b"smoke" not in output and time.monotonic() < deadline:
            if select.select([master], [], [], 0.2)[0]:
                output += os.read(master, 8192)
        assert b"smoke" in output, output[:450]
        fcntl.ioctl(master, termios.TIOCSWINSZ, struct.pack("HHHH", 15, 55, 0, 0))
        os.write(master, b"q")
        assert process.wait(timeout=8) == 0
    finally:
        if process.poll() is None:
            process.kill()
            process.wait()
        os.close(master)
