# Trial only: the heaviest places of the main thread and the core's thread in what `sample` wrote.
import re, sys
text = open(sys.argv[1], errors="replace").read()
for thread in re.split(r"\n(?=    \d+ Thread_)", text.split("Call graph:")[1].split("Total number in stack")[0]):
    head = thread.strip().split("\n")[0]
    if not any(w in head for w in ("main-thread", "openpianotuner.core")): continue
    print(head.strip()[:120])
    for line in thread.split("\n")[1:]:
        m = re.match(r"^([ +!:|]*)(\d+) (.*)", line)
        if m and int(m[2]) >= 40 and len(m[1]) < 130: print(f"{len(m[1]) // 2:3} {m[2]:>5} {re.sub(r'  .in .*?.  .*', '', m[3])[:150]}")
