"""Reads a screen dump. With words, prints the middle of the last thing that carries them; without, everything and where it is."""
import html
import re
import sys

things = re.findall(r'text="([^"]*)"[^>]*?content-desc="([^"]*)"[^>]*?bounds="\[(-?\d+),(-?\d+)\]\[(-?\d+),(-?\d+)\]"', sys.stdin.read())
if len(sys.argv) < 2:
    for text, label, *edges in things:
        if text or label:
            print("  ", *edges, html.unescape(text or label))
    sys.exit()
found = [list(map(int, edges)) for text, label, *edges in things if sys.argv[1] in (html.unescape(text), html.unescape(label))]
if not found:
    sys.exit(1)
left, top, right, bottom = found[-1]
print((left + right) // 2, (top + bottom) // 2)
