# #135: test(M1): build the expected config path with Path::join, so the exit-2 tests pass on Windows

Issue: https://github.com/AlexanderNZ/proctor/issues/135

## What to build

The M1 (`no-public-setter-on-value-equal-class`) tests pass on Windows. Seven tests check that the exit-2 message names the configuration file. They look for the text `.proctor/config.toml`, but on Windows proctor prints the path with backslashes (`...\.proctor\config.toml`). The rule is correct; the tests check a Unix separator.

The failed tests (Windows, stable and 1.90, PR #134):

- `a_domain_whose_every_file_check_exclude_skips_exits_2_and_names_check_exclude`
- `a_role_that_is_not_text_exits_2_with_m1_on_and_names_the_key`
- `a_role_that_proctor_does_not_know_exits_2_with_m1_on_and_names_the_key`
- `packs_exits_2_over_a_role_that_check_refuses`
- `the_pack_on_with_a_map_that_has_no_domain_exits_2_and_says_what_meets_the_need`
- `the_pack_on_with_no_layers_exits_2_and_says_what_meets_the_need`
- `the_rule_named_in_rules_with_a_map_that_has_no_domain_exits_2`

Build the expected path with `Path::join`, as earlier Windows fixes in this repository do. Do not weaken the check to the file name only.

## Acceptance criteria

- [ ] The seven tests pass on the Windows CI jobs (stable and 1.90) and still pass on Linux and macOS.
- [ ] Each test still proves that the message names the configuration file by its path in the repository.
- [ ] No change to `src/`.

