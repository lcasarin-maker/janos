# Reconciliación de Engine

Suite inicial: `f7acc444ae0b2c24f411b4b5428c9da6752f4647`. Los 1033 PASSES siguen vigentes. El nuevo esquema se derivó y publicó en `6427b3e2188aa3e55a2e7aea01a03e76c6f1b23f`. No cambió código de los crates entre ambos commits. El candidato final `e8b6232a133a4af3e463e86778e00eb160f53295` sólo añade UI y su ficha; Engine y AI mantienen los mismos blobs.

Fallos literales de la primera pasada:

```text
test tools::interaction_tools::tests::auto_mode_deletes_inside_a_project_whose_path_has_capitals ... FAILED
test tools::negative_control_tools::tests::a_crashing_test_process_is_not_a_catch ... FAILED
test tools::negative_control_tools::tests::a_mutation_that_breaks_only_the_tests_build_is_not_a_catch ... FAILED
test tools::negative_control_tools::tests::a_mutation_that_breaks_the_build_is_not_a_catch ... FAILED
test tools::negative_control_tools::tests::a_pass_that_ran_no_test_is_not_a_miss ... FAILED
test tools::negative_control_tools::tests::breaking_a_guarded_function_is_caught_and_the_project_is_untouched ... FAILED
test tools::negative_control_tools::tests::the_control_refuses_a_scratch_folder_inside_the_project ... FAILED
test tools::negative_control_tools::tests::unix_only::a_failing_assertion_that_quotes_a_build_error_is_caught ... FAILED
test tools::negative_control_tools::tests::unix_only::a_link_inside_the_project_is_copied_as_a_file ... FAILED
test tools::negative_control_tools::tests::unix_only::the_commands_run_through_the_sandbox_with_the_live_project_read_only ... FAILED
test workspace::tests::the_published_schema_is_current ... FAILED
```

Reejecución selectiva en el mismo binario exactamente sobre los casos fallidos. CWD de esta pasada fuera de `/tmp`; `CARGO_TARGET_DIR` ausente durante la ejecución, un hilo, offline.

SHA `6427b3e2188aa3e55a2e7aea01a03e76c6f1b23f`, cwd `${HOME}/scratch/delfos/janos-normal-wave-cnr-20261219/crates/engine`, rc 0.

```text
flock -x ${HOME}/scratch/delfos/.heavy-slot-2.lock nice -n 19 ionice -c3 ${HOME}/projects/janos/target/debug/deps/craft_anything_engine-bc28de76dd89b68a --test-threads=1 --exact tools::negative_control_tools::tests::a_crashing_test_process_is_not_a_catch
running 1 test
test tools::negative_control_tools::tests::a_crashing_test_process_is_not_a_catch ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1056 filtered out; finished in 0.66s
```

SHA `6427b3e2188aa3e55a2e7aea01a03e76c6f1b23f`, cwd `${HOME}/scratch/delfos/janos-normal-wave-cnr-20261219/crates/engine`, rc 0.

```text
flock -x ${HOME}/scratch/delfos/.heavy-slot-2.lock nice -n 19 ionice -c3 ${HOME}/projects/janos/target/debug/deps/craft_anything_engine-bc28de76dd89b68a --test-threads=1 --exact tools::negative_control_tools::tests::unix_only::a_failing_assertion_that_quotes_a_build_error_is_caught
running 1 test
test tools::negative_control_tools::tests::unix_only::a_failing_assertion_that_quotes_a_build_error_is_caught ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1056 filtered out; finished in 0.61s
```

SHA `6427b3e2188aa3e55a2e7aea01a03e76c6f1b23f`, cwd `${HOME}/scratch/delfos/janos-normal-wave-cnr-20261219/crates/engine`, rc 0.

```text
flock -x ${HOME}/scratch/delfos/.heavy-slot-2.lock nice -n 19 ionice -c3 ${HOME}/projects/janos/target/debug/deps/craft_anything_engine-bc28de76dd89b68a --test-threads=1 --exact tools::negative_control_tools::tests::unix_only::a_link_inside_the_project_is_copied_as_a_file
running 1 test
test tools::negative_control_tools::tests::unix_only::a_link_inside_the_project_is_copied_as_a_file ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1056 filtered out; finished in 0.69s
```

SHA `6427b3e2188aa3e55a2e7aea01a03e76c6f1b23f`, cwd `${HOME}/scratch/delfos/janos-normal-wave-cnr-20261219/crates/engine`, rc 0.

```text
flock -x ${HOME}/scratch/delfos/.heavy-slot-2.lock nice -n 19 ionice -c3 ${HOME}/projects/janos/target/debug/deps/craft_anything_engine-bc28de76dd89b68a --test-threads=1 --exact tools::negative_control_tools::tests::a_mutation_that_breaks_only_the_tests_build_is_not_a_catch
running 1 test
test tools::negative_control_tools::tests::a_mutation_that_breaks_only_the_tests_build_is_not_a_catch ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1056 filtered out; finished in 0.48s
```

SHA `6427b3e2188aa3e55a2e7aea01a03e76c6f1b23f`, cwd `${HOME}/scratch/delfos/janos-normal-wave-cnr-20261219/crates/engine`, rc 0.

```text
flock -x ${HOME}/scratch/delfos/.heavy-slot-2.lock nice -n 19 ionice -c3 ${HOME}/projects/janos/target/debug/deps/craft_anything_engine-bc28de76dd89b68a --test-threads=1 --exact tools::negative_control_tools::tests::a_mutation_that_breaks_the_build_is_not_a_catch
running 1 test
test tools::negative_control_tools::tests::a_mutation_that_breaks_the_build_is_not_a_catch ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1056 filtered out; finished in 0.42s
```

SHA `6427b3e2188aa3e55a2e7aea01a03e76c6f1b23f`, cwd `${HOME}/scratch/delfos/janos-normal-wave-cnr-20261219/crates/engine`, rc 0.

```text
flock -x ${HOME}/scratch/delfos/.heavy-slot-2.lock nice -n 19 ionice -c3 ${HOME}/projects/janos/target/debug/deps/craft_anything_engine-bc28de76dd89b68a --test-threads=1 --exact tools::negative_control_tools::tests::a_pass_that_ran_no_test_is_not_a_miss
running 1 test
test tools::negative_control_tools::tests::a_pass_that_ran_no_test_is_not_a_miss ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1056 filtered out; finished in 0.58s
```

SHA `6427b3e2188aa3e55a2e7aea01a03e76c6f1b23f`, cwd `${HOME}/scratch/delfos/janos-normal-wave-cnr-20261219/crates/engine`, rc 0.

```text
flock -x ${HOME}/scratch/delfos/.heavy-slot-2.lock nice -n 19 ionice -c3 ${HOME}/projects/janos/target/debug/deps/craft_anything_engine-bc28de76dd89b68a --test-threads=1 --exact tools::interaction_tools::tests::auto_mode_deletes_inside_a_project_whose_path_has_capitals
running 1 test
test tools::interaction_tools::tests::auto_mode_deletes_inside_a_project_whose_path_has_capitals ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1056 filtered out; finished in 0.01s
```

SHA `6427b3e2188aa3e55a2e7aea01a03e76c6f1b23f`, cwd `${HOME}/scratch/delfos/janos-normal-wave-cnr-20261219/crates/engine`, rc 0.

```text
flock -x ${HOME}/scratch/delfos/.heavy-slot-2.lock nice -n 19 ionice -c3 ${HOME}/projects/janos/target/debug/deps/craft_anything_engine-bc28de76dd89b68a --test-threads=1 --exact tools::negative_control_tools::tests::breaking_a_guarded_function_is_caught_and_the_project_is_untouched
running 1 test
test tools::negative_control_tools::tests::breaking_a_guarded_function_is_caught_and_the_project_is_untouched ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1056 filtered out; finished in 0.63s
```

SHA `6427b3e2188aa3e55a2e7aea01a03e76c6f1b23f`, cwd `${HOME}/scratch/delfos/janos-normal-wave-cnr-20261219/crates/engine`, rc 0.

```text
flock -x ${HOME}/scratch/delfos/.heavy-slot-2.lock nice -n 19 ionice -c3 ${HOME}/projects/janos/target/debug/deps/craft_anything_engine-bc28de76dd89b68a --test-threads=1 --exact tools::negative_control_tools::tests::unix_only::the_commands_run_through_the_sandbox_with_the_live_project_read_only
running 1 test
test tools::negative_control_tools::tests::unix_only::the_commands_run_through_the_sandbox_with_the_live_project_read_only ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1056 filtered out; finished in 0.66s
```

SHA `6427b3e2188aa3e55a2e7aea01a03e76c6f1b23f`, cwd `${HOME}/scratch/delfos/janos-normal-wave-cnr-20261219/crates/engine`, rc 0.

```text
flock -x ${HOME}/scratch/delfos/.heavy-slot-2.lock nice -n 19 ionice -c3 ${HOME}/projects/janos/target/debug/deps/craft_anything_engine-bc28de76dd89b68a --test-threads=1 --exact tools::negative_control_tools::tests::the_control_refuses_a_scratch_folder_inside_the_project
running 1 test
test tools::negative_control_tools::tests::the_control_refuses_a_scratch_folder_inside_the_project ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1056 filtered out; finished in 0.61s
```

SHA `6427b3e2188aa3e55a2e7aea01a03e76c6f1b23f`, cwd `${HOME}/scratch/delfos/janos-normal-wave-cnr-20261219/crates/engine`, rc 0.

```text
flock -x ${HOME}/scratch/delfos/.heavy-slot-2.lock nice -n 19 ionice -c3 ${HOME}/projects/janos/target/debug/deps/craft_anything_engine-bc28de76dd89b68a --test-threads=1 --exact workspace::tests::the_published_schema_is_current
running 1 test
test workspace::tests::the_published_schema_is_current ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1056 filtered out; finished in 0.00s
```

Nota de representación de rutas. Se sustituyó únicamente el prefijo del directorio personal por `${HOME}`. El texto literal original se conserva en el commit local `6c26f08d10a7245bc03c481fbacea622db4faafb`, blob `12bd2036a117a71e74fdbf9535aaf55605daf806`. Las referencias a los recibos históricos se mantienen.
