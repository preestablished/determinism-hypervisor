#!/usr/bin/env python3
"""Reject empty or renamed scripted-decision gates before executing them."""
import argparse
import platform
import subprocess

PURE = '''validates_workload_bounds_and_explicit_proceed
rejects_lossy_encoding_and_oversized_script
consumes_occurrences_not_names_or_iseq
exhaustion_and_missing_decide_latch_first_error
reports_unused_and_resets_between_runs
decision_error_status_table_roundtrips
staged_choice_advances_only_after_commit
duplicate_decide_preserves_accepted_count
finish_errors_are_sticky_and_first_wins
scripted_decision_tree_model_golden_vectors'''.split()

def require(command, names):
    output = subprocess.check_output(command, text=True)
    found = {line.removesuffix(': test') for line in output.splitlines() if line.endswith(': test')}
    missing = set(names) - found
    if missing:
        raise SystemExit('missing required tests: ' + ', '.join(sorted(missing)))
    print(f'verified {len(names)} required tests')


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--host', action='store_true')
    args = parser.parse_args()
    require(['cargo', 'test', '-p', 'dh-worker', '--lib', 'scripted_decisions', '--', '--list'],
            ['scripted_decisions::tests::' + name for name in PURE])
    if args.host:
        return
    if platform.machine() != 'x86_64':
        raise SystemExit('scripted live gate requires x86_64')
    raise SystemExit('live acceptance target not installed yet')


if __name__ == '__main__':
    main()
