# Trial only: what the main thread does in the samples of several returns. tree.py <files>
import re, sys, collections
total = 0; kinds = {k: [0, collections.Counter()] for k in ('pictures for the switcher', 'everything else')}; files = 0
for f in sys.argv[1:]:
    text = open(f, errors="replace").read()
    if "Call graph:" not in text: continue
    files += 1
    for thread in re.split(r"\n(?=    \d+ Thread_)", text.split("Call graph:")[1].split("Total number in stack")[0]):
        lines = thread.strip("\n").split("\n")
        if "main-thread" not in lines[0]: continue
        rows = []
        for line in lines[1:]:
            m = re.match(r"^([ +!:|]*)(\d+) (.*)", line)
            if m: rows.append((len(m[1]) // 2, int(m[2]), re.sub(r"\s+\[0x.*", "", m[3])))
        total += int(re.match(r"\s*(\d+)", lines[0])[1])
        stack = []
        for i, (d, n, name) in enumerate(rows):
            while stack and stack[-1][0] >= d: stack.pop()
            names = [s[1] for s in stack]
            inner = 0
            for e, k, _ in rows[i + 1:]:
                if e <= d: break
                if e == d + 1: inner += k
            short = re.sub(r"  \(in (.*?)\).*", r"  <\1>", name)
            own = n - inner
            path = names + [short]
            if own > 0 and not ("mach_msg2_trap" in short and any("__CFRunLoopServiceMachPort" in x for x in path)):
                kind = kinds['pictures for the switcher' if any("napshot" in x and "UIKitCore" in x for x in path) else 'everything else']
                kind[0] += own
                for x in set(path): kind[1][x] += own
            stack.append((d, short))
print(f"{files} samples, {total} looks")
for name, (busy, app) in kinds.items():
    print(f"==== {name}: {busy} looks at work")
    for who, ours in (("the app's own", True), ("the system's", False)):
        print(f"-- {who} functions, with all they call")
        for x, n in [y for y in app.most_common() if ("<OpenPianoTuner" in y[0]) == ours and y[1] * 50 > busy][:60 if ours else 130]: print(f"{n:6} {x[:160]}")
