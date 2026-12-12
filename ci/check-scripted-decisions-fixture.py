#!/usr/bin/env python3
"""Validate the pinned fixture manifest and both booted artifact digests."""
from pathlib import Path
import sys
import json
from scripted_decisions_fixture import validate

if __name__ == '__main__':
    root = Path(__file__).resolve().parent.parent
    revision = (root / 'ci/scripted-decisions-guest-sdk.rev').read_text().strip()
    print(json.dumps(validate(Path(sys.argv[1]), revision), sort_keys=True))
