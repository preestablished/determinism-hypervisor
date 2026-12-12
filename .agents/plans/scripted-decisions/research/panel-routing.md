# Panel route evidence

The installed helper doctor initially accepted Opus and Sol and rejected the historical Cursor flags for Grok. The Cursor executable name is a symlink to the native Grok binary in this environment. No generation failed in that probe. Operator explicitly requested Grok via grok.

`native-panel.py` imports the skill's unchanged panel.py, retaining concurrent execution, isolated temporary workspaces, process-group timeout, response parsing, packet-size bound, output layout and model verification. It changes only native Grok transport/preflight and portable metadata paths; it additionally strips native provider override variables from children. No login/configuration was changed.

Native Grok preflight verified access-token authentication through `grok whoami --format json` (account identity discarded) and `grok models` listed `grok-4.7`; `grok-4.7-high` is not a native catalog slug. Explicit model grok-4.7 plus high reasoning effort is used. The adapted doctor returned ready for all three seats. Claude and Codex retain their helper-verified subscription routes. CLI identity metadata is distinct from inferred serving identity.

All generation invocations pass --timeout 1800. Host process sessions yield and are polled without a terminating outer deadline, allowing more than 1830 seconds. No native subagents used. Any generation timeout or internal CLI error gets one retry in a new directory. Packet SHA links are kept per invocation. This session does not run review-gauntlet; that is reserved for the later implementation session.
