"""Reads a screen dump and prints the middle of the last thing that carries the given words."""
import re
import sys

words = re.escape(sys.argv[1])
found = re.findall(rf'(?:text|content-desc)="{words}"[^>]*?bounds="\[(\d+),(\d+)\]\[(\d+),(\d+)\]"', sys.stdin.read())
if not found:
    sys.exit(1)
left, top, right, bottom = map(int, found[-1])
print((left + right) // 2, (top + bottom) // 2)
