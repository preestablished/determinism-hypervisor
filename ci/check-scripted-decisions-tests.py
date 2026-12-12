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

def require(command, names, *, non_ignored=False):
    output = subprocess.check_output(command, text=True)
    entries = [line.removesuffix(': test') for line in output.splitlines() if line.endswith(': test')]
    if len(entries) != len(set(entries)):
        raise SystemExit('duplicate test names')
    found = {line.removesuffix(': test') for line in output.splitlines() if line.endswith(': test')}
    missing = set(names) - found
    if missing:
        raise SystemExit('missing required tests: ' + ', '.join(sorted(missing)))
    if non_ignored:
        ignored_output = subprocess.check_output(command[:-1] + ['--ignored', '--list'], text=True)
        ignored = {line.removesuffix(': test') for line in ignored_output.splitlines() if line.endswith(': test')}
        if set(names) & ignored:
            raise SystemExit('required tests must not be ignored: ' + ', '.join(sorted(set(names) & ignored)))
    print(f'verified {len(names)} required tests')


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--host', action='store_true')
    args = parser.parse_args()
    require(['cargo', 'test', '-p', 'dh-worker', '--lib', 'scripted_decisions', '--', '--list'],
            ['scripted_decisions::tests::' + name for name in PURE], non_ignored=True)
    if args.host:
        return
    if platform.machine() != 'x86_64':
        raise SystemExit('scripted live gate requires x86_64')
    names = ['linux_scripted_decisions_' + name for name in (
        'two_scripts_diverge', 'dhilog_replays_20x', 'exhausted_fails_typed',
        'unused_and_reset', 'shared_prefix_before_k', 'fork_starts_empty',
        'resealed_wrong_end_diverges', 'same_branch_repeats',
        'frame_capture_error_before_first_frame')]
    command = ['cargo', 'test', '-p', 'dh-worker', '--test', 'scripted_decisions', '--release']
    require(command + ['--', '--ignored', '--list'], names)
    replay_test = 'linux_scripted_decisions_dhilog_replays_20x'
    require(command + [replay_test, '--', '--ignored', '--exact', '--list'], [replay_test])
    service = ['cargo', 'test', '-p', 'dh-worker', '--lib', '--release']
    stream_names = ['service::tests::' + name for name in (
        'scripted_stream_nonempty_usage_and_consumption',
        'scripted_stream_capture_error_faults_after_consumption',
        'scripted_stream_rejects_batched_inject')]
    unary_names = ['service::tests::scripted_unary_capture_error_discards_suffix']
    require(service + ['--', '--list'], stream_names + unary_names, non_ignored=True)
    # Pin the actual filters used by the CI execution steps, as well as names.
    require(service + ['scripted_stream_', '--', '--list'], stream_names)
    require(service + ['scripted_unary_capture_error_discards_suffix', '--', '--list'], unary_names)


if __name__ == '__main__':
    main()
