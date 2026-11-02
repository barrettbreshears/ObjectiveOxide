# Explicit child configuration forwarding

The configured and system ScalarVm hosts accept `scalar.settings` and
`scalar.secrets`: newline-delimited lists of parent public and private binding
names to grant to the child. Without either selector, parent bindings are not
inherited. These selectors do not grant filesystem, clock or random access.

Names must be nonempty, at most 128 UTF-8 bytes, and contain no NUL, CR or LF.
Each selector is limited to 8192 UTF-8 bytes; the combined selection is limited
to 64 names and the StringSettings metadata budget of 8192 characters.
Duplicates, including overlap between lists, are refused. Missing bindings are
refused. Declared private names and reserved private configuration keys cannot
be forwarded as public settings.

Resolution stages both snapshots before publishing either. Failed resolution
leaves existing child seeds unchanged, and host runners do not execute the
child after a forwarding diagnostic. Staging retains the VM's existing public
and private binding and character limits. Explicit empty selectors clear both
snapshots. Private values use the existing bound-secret representation.

The regression in `scalar_forwarding_tests.rs` checks selection, default
isolation, missing and duplicate grants, private declassification refusal and
atomic rollback in the source interpreter and bytecode VM. The native host
smoke script additionally exercises actual compiled hosts with local fixture
secrets. Native and package qualification results must be checked separately;
this change does not migrate the default CLI or qualify a production release.
