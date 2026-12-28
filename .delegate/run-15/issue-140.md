# #140: test(thresholds): build the expected config path with Path::join, so the exit-2 tests pass on Windows

Issue: https://github.com/AlexanderNZ/proctor/issues/140

## What to build

The `[thresholds]` tests pass on Windows. `assert_stops_with` checks that the exit-2 message holds `.proctor/config.toml: `, but on Windows proctor prints the path with backslashes (`...\.proctor\config.toml: `). It's the same bug as #135, in another test file. The earlier Windows run stopped at the M1 tests, so these were hidden.

The failed tests (Windows, stable and 1.90, CI run 52202728307):

- `a_bad_table_stops_check_when_no_rule_runs_and_when_the_rule_is_off`
- `a_key_that_names_a_rule_about_allow_comments_says_it_takes_no_threshold_not_that_it_is_unknown`
- `a_key_that_names_a_rule_with_no_threshold_stops_check_and_lists_the_rules_that_take_one`
- `a_key_that_names_no_rule_stops_check_and_lists_the_rules_that_take_a_threshold`
- `a_value_that_is_not_a_whole_number_in_the_range_stops_check_and_shows_what_was_found`
- `an_x2_value_that_is_not_a_whole_number_in_the_range_stops_check_and_shows_what_was_found`

Build the expected path with `Path::join`, as #135 did. Do not weaken the check to the file name only.

## Acceptance criteria

- [ ] The six tests pass on the Windows CI jobs (stable and 1.90) and still pass on Linux and macOS.
- [ ] Each test still proves that the message names the configuration file by its path, followed by `: `.
- [ ] No other test in `tests/` checks a config path with a hard-coded `/` (a search of `tests/` shows none left).
- [ ] No change to `src/`.

