"""Compare the ARM smoke app's imports with the native public header."""
import argparse
import re
import subprocess

p = argparse.ArgumentParser(description=__doc__)
p.add_argument("header", help="Official eadk.h, at the documented revision")
p.add_argument("elf", help="Relocatable ARM smoke app")
p.add_argument("--nm", default="llvm-nm")
args = p.parse_args()
header = subprocess.check_output(
    ["cc", "-DPLATFORM_DEVICE=1", "-E", "-P", args.header], text=True
)
public = set(re.findall(r"\b(eadk_[a-z_0-9]+)\s*\([^;{}]*\)\s*;", header))
public.update(re.findall(r"^extern\s+[^;]+\b(eadk_[a-z_0-9]+)\s*;", header, re.M))
imports = subprocess.check_output([args.nm, "--undefined-only", args.elf], text=True)
actual = set(re.findall(r"\bU\s+(eadk_[a-z_0-9]+)$", imports, re.M))
if not public or actual != public:
    raise SystemExit(f"Missing public symbols: {sorted(public-actual)}\nUnlisted imports: {sorted(actual-public)}")
print(f"Matched {len(public)} native EADK symbols")
