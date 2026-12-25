#!/usr/bin/env bash
# For GitHub's Macs only: sets up a simulated IPP printer (part of CUPS), lets the test print a
# borderless photo into it and checks that the page arrives.
set -euo pipefail
[ -n "${GITHUB_ACTIONS:-}" ] || { echo "Only meant for GitHub Actions: it adds a printer."; exit 1; }
dir=$(mktemp -d)
# -c: macOS lacks the helper that -P uses by default; the page only has to arrive.
ippeveprinter -v -v -c /usr/bin/true -P tools/fake-photo-printer.ppd -p 8631 -k -d "$dir" -r off "Fake Photo Printer" > "$dir/printer.log" 2>&1 &
pid=$!
trap 'kill $pid 2>/dev/null || true; tail -40 "$dir/printer.log"; ls -l "$dir"' EXIT
for _ in $(seq 1 20); do nc -z localhost 8631 && break; sleep 0.5; done
sudo lpadmin -p Fake_Photo -E -v ipp://localhost:8631/ipp/print -m everywhere -D "Fake Photo"
lpstat -p Fake_Photo -l || true
ipptool -tv ipp://localhost:8631/ipp/print get-printer-attributes.test 2>/dev/null | grep -E "media-(supported|default|type-supported|source-supported|col-database)" | cut -c1-1500 || true
lpoptions -p Fake_Photo -l | cut -c1-300 || true
MRPP_FAKE_PRINTER="Fake Photo" cargo test --locked fake_printer -- --ignored --nocapture
for _ in $(seq 1 30); do
    if find "$dir" -type f ! -name printer.log -size +1k | grep -q .; then
        echo "The page arrived:"
        find "$dir" -type f ! -name printer.log -exec file {} +
        exit 0
    fi
    sleep 1
done
echo "Nothing arrived at the printer"
lpstat -W all -o || true
sudo tail -40 /var/log/cups/error_log || true
exit 1
