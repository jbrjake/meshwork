# TRACE.md — requirement → test map (MW-J5)

Machine-checked by `verify_meshwork.sh` §6: every MW-* MUST must have a row; `done` rows must cite tests that exist (or be gate/pilot-satisfied); `planned` rows fail the gate under `--strict` (v1 acceptance). Flip a row to `done` only in the same commit as its passing test.

| req | tests | status |
|---|---|---|
| MW-A1 | `parse::roundtrip_hand_edited`, `e2e::add_show_roundtrip`, `e2e::archive_compact`, `e2e::archive_move_refuses_to_overwrite`, `e2e::set_body_in_a_bundle_mints_no_task` | done |
| MW-A2 | `tables::memtable_no_disk`, `e2e::cache_delete_safe` | done |
| MW-A3 | `e2e::init_layout` (nothing written outside repo, no hooks) | done |
| MW-A4 | `id::collision_reroll`, `e2e::bare_alias_is_not_an_id`, `e2e::merge_duplicate_id`, `e2e::duplicate_id_fix_reslugs_fewer_inbound`, `e2e::duplicate_id_fix_untracked_copy_loses`, `e2e::fix_keeps_a_duplicate_named_without_its_id` | done |
| MW-A5 | `lint::description_size_warn`, `e2e::show_caps` | done |
| MW-A6 | `parse::unknown_field_warns` | done |
| MW-B1 | `tables::edge_kinds`, `e2e::dep_edit`, `e2e::dep_add_block_style_needs` | done |
| MW-B2 | `lint::cycle_needs`, `lint::cycle_parent`, `e2e::needs_cycle_is_refused_and_lint_ends`, `e2e::parent_cycle_is_refused_and_tree_ends` | done |
| MW-B3 | `e2e::crossrepo_resolution`, `lint::parent_crossrepo_error` | done |
| MW-B4 | `query::category_segment_prefix` | done |
| MW-B5 | `query::labels_orthogonal` | done |
| MW-B6 | `e2e::ready_golden` (container-exclusion + unresolved-blocks cases) | done |
| MW-B7 | `lint::parent_rollup_warn` | done |
| MW-B8 | `e2e::tree_why_blocked_golden` (5-deep chain, cosmetic level names) | done |
| MW-C1 | `e2e::raw_sql_tables`, `e2e::query_limit_leading_path`, `e2e::q_refuses_statements_that_write`, `e2e::q_similar_to_with_the_standard_wildcards_says_how_it_was_read` (the dialect's `SIMILAR TO`, said), `e2e::q_recursive_cte_column_list_is_read_on_the_refusal` (where a recursive CTE's column list holds, said) | done |
| MW-C2 | `e2e::tree_why_blocked_golden`, `e2e::why_counts_what_other_stores_wait_on` (with a registry the placement is the union's row), `e2e::why_answers_when_a_sibling_store_does_not_load` | done |
| MW-C3 | `e2e::json_stable_shapes` | done |
| MW-C4 | gate §7 (`perf::ready_1k_cold`, `perf::portfolio_20_repos`) | done |
| MW-D1 | `e2e::show_caps`, `e2e::ready_golden` | done |
| MW-D2 | `e2e::caps_and_more_marker` | done |
| MW-D3 | `e2e::prime_budget` | done |
| MW-D4 | `e2e::cli_surface_frozen` | done |
| MW-D5 | `unit::budget_bytes_not_lines` | done |
| MW-E1 | `e2e::transitions` | done |
| MW-E2 | `e2e::close_gating`, `e2e::close_waive_recorded`, `e2e::waive_reason_is_checked`, `e2e::close_keeps_writes_made_during_the_verify`, `e2e::needs_verify` (amendment), `e2e::verify_migration_native_dsl_ungated`, `e2e::verify_migration_run_vacuous_zero_passed_fails` (amendment: DSL preferred, cargo-test vacuity) | done |
| MW-E3 | `e2e::log_append_on_transitions`, `e2e::log_table_minted_forms` (the record made queryable) | done |
| MW-E4 | `e2e::discovered_from_edge` | done |
| MW-E5 | `e2e::verify_trust_gate_refuses_unapproved`, `e2e::verify_trust_changed_text_revokes`, `e2e::verify_trust_env_grant_for_ci`, `e2e::verify_migration_run_store_only_ungated`, `e2e::verify_migration_run_rode_along_gates`, `e2e::verify_migration_malformed_refuses`, `verify_dsl::regex_that_does_not_compile_is_malformed`, `e2e::verify_regex_that_does_not_compile_is_refused_where_authored`, `e2e::verify_migration_lint_pressure` (§12b gate routing + verify-shell pressure), `lint::verify_changed_since_approval`, `e2e::prime_flags_verify_changed_since_approval` (silent weakening surfaced as approved-vs-current), `e2e::batch_authored_verify_preapproved` (batch documents join approve-at-mint), `e2e::merged_cache_file_approvals_approve_nothing`, `e2e::merged_cache_file_runners_route_nothing`, `e2e::merged_cache_file_under_another_spelling`, `e2e::merged_cache_file_behind_a_tracked_link`, `ride_along::clone_own_refuses_a_file_git_tracks`, `ride_along::clone_own_refuses_a_link_to_a_file_git_tracks`, `ride_along::clone_own_refuses_where_git_cannot_say` (a `.cache` file git tracks approves and routes nothing) | done |
| MW-E6 | `verify_dsl::run_on_names_a_platform`, `verify_dsl::run_on_refuses_a_range_under_linux`, `runner::a_description_satisfies_its_on`, `e2e::runner_routes_a_run` | done |
| MW-E7 | `runner::first_runner_in_file_order_takes_the_run`, `e2e::runner_routes_a_run`, `e2e::runner_refuses_when_none_satisfies`, `e2e::runner_refuses_a_description_that_differs`, `e2e::runner_passes_over_a_box_that_is_down`, `e2e::runner_failure_is_never_retried_elsewhere`, `runner::every_runner_that_satisfies_is_tried_in_order`, `lint::verify_no_runner`, `e2e::runner_absence_is_said_at_authoring_start_and_lint`, `e2e::runner_clock_does_not_wait_on_a_held_pipe`, `e2e::runner_clock_ends_what_the_run_started`, `e2e::runner_clock_an_interrupt_ends_what_the_run_started`, `e2e::start_says_when_the_red_check_ran_nothing_for_a_runner_that_is_down`, `e2e::start_says_when_the_red_check_ran_nothing_for_a_description_that_differs`, `e2e::start_says_when_the_red_check_ran_nothing_for_a_runner_that_never_answers`, `e2e::start_says_when_the_red_check_ran_nothing_for_a_runner_the_clone_lacks`, `e2e::start_says_when_the_red_check_ran_nothing_and_only_then`, `e2e::start_names_the_runner_a_down_one_is_passed_over_for`, `runner::fails_closed_on_linux_for_what_is_no_linux`, `runner::fails_closed_on_a_range_for_a_machine_with_no_version`, `runner::fails_closed_on_a_file_that_cannot_be_read`, `e2e::runner_garbage_is_refused_and_never_routed_around`, `e2e::runner_json_says_where_it_ran` | done |
| MW-F1 | `parse::docs_links`, `e2e::docs_crossrepo_ref`, `e2e::fix_rewrites_the_docs_link_once` | done |
| MW-F2 | `e2e::show_docs_excerpts` | done |
| MW-F3 | `lint::anchor_missing_warn`, `lint::anchor_github_slug_and_nearest_heading` | done |
| MW-K1 | `e2e::comment_attach`, `parse::comment_format`, `e2e::claim_identity_is_one_chain` | done |
| MW-K2 | `e2e::comment_attach` | done |
| MW-K3 | `lint::attachment_size_warn` | done |
| MW-K4 | `e2e::add_show_roundtrip` | done |
| MW-G1 | `e2e::repo_self_contained` | planned |
| MW-G2 | `e2e::registry_overrides`, `e2e::portfolio_ready_resolves_a_former_repo_name` | done |
| MW-G3 | `e2e::portfolio_union_golden` | done |
| MW-G4 | `e2e::portfolio_next_ordering`, `e2e::portfolio_ready_total_order` | done |
| MW-G5 | `e2e::absent_repo` | done |
| MW-H1 | `e2e::mirror_create`, `e2e::mirror_append` | planned |
| MW-H2 | `e2e::mirror_never_mutates` | planned |
| MW-H3 | `e2e::mirror_idempotent` | planned |
| MW-H4 | `e2e::mirror_status_reports_only` | planned |
| MW-H5 | `e2e::offline_all` | done |
| MW-I1 | `e2e::merge_concurrent_worktrees`, `e2e::set_replaces_a_block_value_whole`, `e2e::union_merge_of_two_sets_is_loud`, `e2e::union_merge_keeps_a_new_key_out_of_a_refreshed_handoff`, `e2e::union_merge_of_two_handoffs_is_loud`, `e2e::concurrent_writes_all_land` | done |
| MW-I2 | `e2e::merge_union_poison`, `e2e::invalid_visible`, `e2e::fix_drops_a_duplicated_block_whole` | done |
| MW-J1 | gate §§1–2 + Cargo.toml dep review (done at B0) | planned |
| MW-J2 | gate §§4–5 | planned |
| MW-J3 | `e2e::import_todo_golden`, `e2e::import_nested_checkboxes` + M1.9 pilot checklist (sazed abe358b, 2026-08-07) | done |
| MW-J4 | `fixtures::corpus_covers_features` | done |
| MW-J5 | gate §6 (this file's own checker) | planned |
| MW-J6 | `e2e::offline_all` + stub-gh harness | done |
| MW-S1 | `tables::views_registered`, `conformance::views_golden` | done |
| MW-S2 | `conformance::views_golden` (a bless from the six tables + `clock` alone) | done |
| MW-S3 | `conformance::views_golden` (nonconforming stamps in the fixture project NULL) | done |
| MW-S4 | `lint::discovered_cycle`, `conformance::views_golden` | planned |
| MW-S5 | `tables::views_registered` (the window rides on `clock`) | done |
| MW-S6 | `e2e::prime_pulse_matches_view`, `e2e::prime_pulse_asks_match_union`, `e2e::prime_next_cites_closed`, `e2e::why_counts_what_other_stores_wait_on` (the top unlocker is the union's) | done |
| MW-S7 | `e2e::prime_pulse_matches_view` | done |
| MW-S9 | `lint::handoff_cites_closed`, `lint::seq_collision`, `lint::views_findings`, `e2e::implicit_edge_ignores_fix_log_lines` | done |
| MW-S10 | `e2e::set_handoff_mints_log_line`, `e2e::show_lineage_line` | done |
| MW-S11 | `arch::analytics_fences` | planned |
| MW-S12 | `e2e::ready_unchanged_by_views` | planned |
| MW-S13 | `arch::analytics_fences` | planned |
| MW-S14 | `e2e::portfolio_q_never_prunes` | done |
| MW-S15 | `e2e::offline_all` (the view sessions run under it) | planned |
| MW-S16 | `conformance::views_golden` (a reopened task in the fixture is not a closure) | done |
| MW-S17 | `e2e::ready_since_column`, `graph::ready_since_column_rust_matches_view`, `e2e::lint_ready_stale`, `conformance::views_golden` | done |
| MW-S18 | `e2e::upstream_closures_view_and_bookmark`, `e2e::upstream_closures_view_and_bookmark_rows`, `e2e::upstream_closures_view_and_bookmark_quiet`, `graph::upstream_rust_matches_view`, `conformance::views_golden` | done |
| MW-L1 | `e2e::add_refuses_a_value_that_breaks_the_file`, `e2e::add_set_frontmatter_flags`, `e2e::set_docs_replace`, `e2e::set_body_keeps_the_tail_past_an_unclosed_fence`, `e2e::set_label_adds_and_unlabel_removes`, `e2e::set_label_keeps_a_block_list_and_what_add_wrote`, `e2e::set_label_refuses_before_it_writes`, `e2e::cli_surface_frozen` | done |
| MW-L2 | `e2e::ask_surfaced_until_answer_done`, `e2e::ask_resurfaces_on_dropped_answer`, `e2e::asks_survive_a_sibling_store_that_does_not_load` | done |
| MW-L3 | `e2e::prime_inbox_ten_and_verb` | planned |
| MW-L4 | `e2e::prime_leads_with_a_stale_ask` | done |
| MW-L5 | `e2e::outbound_asks_out_of_ready`, `e2e::asks_out_line_answered_state` | done |
| MW-L6 | `e2e::prime_footer_rules` (rendered inside the MW-D3 budget) | done |
| MW-L7 | `arch::no_cross_store_writes`, `e2e::offline_all` | planned |
| MW-M1 | `e2e::stats_tables`, `e2e::portfolio_stats`, gate §7 (`perf::stats_1k_cold`) | done |
| MW-M2 | `e2e::asks_verb_in_and_out`, `e2e::prime_inbox_lists_all_or_names_the_verb` | done |
| MW-M3 | `e2e::portfolio_search`, `e2e::portfolio_search_never_prunes` | done |
| MW-M4 | `e2e::show_comment_count` | planned |
| MW-M5 | `e2e::ready_scoped_to_focus`, `e2e::ready_scoped_to_focus_in_prime`, `e2e::ready_scoped_to_focus_for_a_repo`, `e2e::ready_scoped_to_focus_leaves_the_stale_ask_leading`, `e2e::owed_to_others_agrees_with_ready_for` (the pulse's count and `--for` read one set) | done |
| MW-M6 | `e2e::block_director_question_leads_prime`, `e2e::block_director_question_replaced_and_released`, `e2e::close_says_an_open_director_question_went_unanswered`, `lint::lint_director_gate_in_prose`, `lint::lint_director_gate_reads_the_other_word`, `lint::lint_director_gate_reads_the_body`, `e2e::verify_waits_on_the_director_answered_line` (a task whose work is the answer closes on the answered line), `e2e::batch_files_a_held_question` (a batch document with the key is filed as `block --director` leaves a task), `lint::lint_question_unheld`, `e2e::lint_names_a_question_nothing_holds` (the key on a live task that is not blocked) | done |
| MW-M7 | `e2e::lint_fix_scoped_to_one_id`, `e2e::lint_fix_scoped_to_one_id_leaves_the_store_to_bare_fix`, `e2e::lint_scoped_to_session_touched`, `e2e::lint_scoped_to_session_touched_carries_what_it_caused_elsewhere`, `e2e::lint_scoped_to_session_touched_by_every_writing_verb` | done |
| MW-M8 | `graph::strand_rust_matches_its_sql` (the model's rows are DESIGN's statements'), `e2e::portfolio_strand` (the read: text, `--json`, no prune), `e2e::portfolio_strand_tables_are_the_published_sql` (the skill's statements under `portfolio q` give the verb's rows), `graph::strand_skill_publishes_designs_sql`, `e2e::portfolio_strand_refuses_a_seed_that_names_nothing`, `e2e::portfolio_strand_text_is_clamped`; gate §7 (`perf::portfolio_strand_20_repos`) | done |
| MW-N1 | `verify_dsl::run_package_target_tokens`, `e2e::close_run_scoped_argv`, `e2e::scoping_value_refuses_a_leading_dash` | done |
| MW-N2 | `verify_dsl::run_dash_refused_names_spelling` | done |
| MW-N3 | `verify_dsl::lacks_predicate`, `e2e::lacks_missing_path_refuses` | done |
| MW-N4 | `verify_dsl::exists_single_segment_glob`, `verify_dsl::contains_dir_refused` | done |
| MW-N5 | `e2e::verify_children_done_arm`, `e2e::verify_children_done_arm_is_grammar`, `e2e::children_done_refuses_an_unreadable_child`, `verify_dsl::grammar_corpus_golden` | done |
| MW-N6 | `verify_dsl::manifest_names_a_second_workspace`, `verify_dsl::manifest_refuses_what_is_not_a_cargo_toml_of_the_repo`, `e2e::manifest_runs_a_second_workspaces_tests`, `e2e::manifest_through_a_symlink_out_of_the_repo_is_refused`, `verify_dsl::manifest_refuses_a_crate_inside_the_store`, `e2e::manifest_inside_the_store_runs_nothing`, `e2e::manifest_inside_the_store_through_a_link_is_refused` | done |
| MW-T1 | `parse::covers_key`, `tables::covers_projection` | done |
| MW-T2 | `format::clause_ref_survives_heading_edit` | done |
| MW-T3 | `e2e::cover_pins_hash`, `lint::covers_hand_written` | done |
| MW-T4 | `lint::spec_drift` | done |
| MW-T5 | `e2e::spec_audit`, `e2e::portfolio_spec_audit` | done |
| MW-T6 | `lint::spec_drift_unversioned_corpus` | done |
