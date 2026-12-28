#!/usr/bin/env python3
import re
import subprocess
import sys

args = ["cargo", "test", *sys.argv[1:]]
proc = subprocess.Popen(
    args,
    stdout=subprocess.PIPE,
    stderr=subprocess.STDOUT,
    text=True,
    bufsize=1,
)

suite_re = re.compile(r"^\s*Running\s+(?:unittests\s+)?(\S+)")
test_re = re.compile(r"^test\s+(\S+)\s+\.\.\.\s+(ok|FAILED|ignored)")
sum_re = re.compile(
    r"^test result:\s+\w+\.\s+(\d+)\s+passed;\s+(\d+)\s+failed;\s+(\d+)\s+ignored;.*finished in\s+([0-9.]+)s"
)

current_suite = "unit"
total_pass = 0
total_fail = 0
total_skip = 0
total_time = 0.0
printed_any = False
in_failures = False
raw_lines = []
failure_lines = []

print("=== CodeCraft Unit- & Integrationstests ===")
for line in proc.stdout:
    raw_lines.append(line)
    s = line.rstrip("\n")

    if s == "failures:":
        in_failures = True
    if in_failures:
        failure_lines.append(s)
        continue

    m_suite = suite_re.match(s)
    if m_suite:
        current_suite = m_suite.group(1)
        continue

    m_test = test_re.match(s)
    if m_test:
        printed_any = True
        full_name, status = m_test.groups()
        if "::" in full_name:
            mod, name = full_name.rsplit("::", 1)
            mod = mod.removesuffix("::tests")
        else:
            mod, name = current_suite, full_name

        if status == "ok":
            badge = "✓ PASS"
        elif status == "ignored":
            badge = "○ SKIP"
        else:
            badge = "✗ FAIL"
        print(f"{badge} | {mod:<26} | {name}")
        continue

    m_sum = sum_re.match(s)
    if m_sum:
        total_pass += int(m_sum.group(1))
        total_fail += int(m_sum.group(2))
        total_skip += int(m_sum.group(3))
        total_time += float(m_sum.group(4))

rc = proc.wait()

if not printed_any and rc != 0:
    sys.stdout.write("".join(raw_lines))
    sys.exit(rc)

if failure_lines:
    print("\n" + "\n".join(failure_lines))

print("----------------------------------------------------------------")
print(f"Gesamt: {total_pass} PASS, {total_skip} SKIP, {total_fail} FAIL in {total_time:.2f} s")
sys.exit(rc)
