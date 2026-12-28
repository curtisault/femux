# Conformance

Every requirement of a milestone maps to at least one test (REQ-TEST-002). A requirement is done
when its tests are listed here and pass. Test names are `crate` `module::test`.

## 0.1.0

| Requirement | Tests | Status |
| --- | --- | --- |
| REQ-ARCH-001 | femux-test `repo::arch_001_daemon_has_no_ui_dependencies` | pass |
| REQ-ARCH-002 | femux-test `repo::arch_002_clients_and_plugins_use_the_protocol_only` | pass |
| REQ-ARCH-003 | femux-test `repo::arch_003_client_restart_keeps_panes` | pass |
| REQ-ARCH-004 | femux-cli `binary::arch_004_plain_femux_starts_a_daemon_and_attaches`, `binary::arch_004_daemon_subcommand_detaches_and_refuses_a_second` | pass |
| REQ-PTY-001 | femux-test `pty::pty_001_own_session_and_group` (Linux) | pass |
| REQ-PTY-002 | femux-test `pty::pty_002_foreground_process_and_cwd` | pass |
| REQ-PTY-003 | femux-test `pty::pty_003_busy_pane_does_not_block_others` | pass |
| REQ-PTY-004 | femux-test `pty::pty_004_signals` | pass |
| REQ-PTY-005 | femux-test `pty::pty_005_pane_ids_are_ulids`, `store::store_004_sessions_come_back_with_their_ids_layout_and_marks` | pass |
| REQ-PTY-006 | femux-daemon `pty::tests::env_filter_matches_names_and_prefixes`; femux-test `pty::pty_006_live_environment_is_unfiltered`, `store::store_004_sessions_come_back_with_their_ids_layout_and_marks` (persisted env) | pass |
| REQ-PTY-007 | femux-test `pty::pty_007_pane_environment` | pass |
| REQ-VT-001 | femux-test `vt::vt_001_each_pane_has_its_own_terminal` | pass |
| REQ-VT-002 | femux-vt `tests::only_dirty_rows_are_copied`, `tests::resize_reshapes_grid`; femux-test `vt::vt_002_frames_carry_cell_diffs` | pass |
| REQ-VT-003 | femux-vt `history::tests::scrollback_is_capped`; femux-test `vt::vt_003_scrollback_default_and_configurable` | pass |
| REQ-VT-004 | femux-test `vt::vt_004_slow_client_gets_newest_state_not_backlog`, `protocol::proto_040_one_unacked_frame_coalesces` | pass |
| REQ-VT-005 | femux-vt `history::tests::records_prompt_marks`; femux-test `vt::vt_005_prompt_marks` | pass |
| REQ-QRY-001 | femux-vt `query::tests::*`; femux-test `query::qry_001_daemon_answers_queries` | pass |
| REQ-QRY-002 | femux-vt `query::tests::answers_from_host_caps`; femux-test `query::qry_002_answers_follow_the_attached_client` | pass |
| REQ-QRY-003 | femux-test `query::qry_003_panes_get_encoded_input_only` | pass |
| REQ-SESS-001 | femux-test `session::sess_001_hierarchy_and_unique_names` | pass |
| REQ-SESS-002 | femux-daemon `layout::tests::*`; femux-test `session::sess_002_layout_tree_nodes` | pass |
| REQ-SESS-003 | femux-test `session::sess_003_one_event_per_mutation` | pass |
| REQ-SESS-004 | femux-test `session::sess_004_marks` | pass |
| REQ-SESS-005 | femux-test `session::sess_005_zoom_shows_only_focused_pane` | pass |
| REQ-VIEW-001 | femux-test `view::view_001_each_client_has_its_own_tab_and_size` | pass |
| REQ-VIEW-002 | femux-test `view::view_002_tab_size_is_minimum_of_viewers` | pass |
| REQ-VIEW-003 | femux-test `view::view_003_other_tabs_do_not_constrain` | pass |
| REQ-VIEW-004 | femux-test `view::view_004_resizes_are_debounced` | pass |
| REQ-EVT-001 | femux-daemon `bus::tests::seq_is_monotonic_and_stamped`; femux-test `events::evt_001_seq_ts_kind` | pass |
| REQ-EVT-002 | femux-daemon `bus::tests::filters_by_kind_session_and_pane`, `bus::tests::slow_subscriber_gets_events_lost_and_continues`; femux-test `events::evt_002_filters_and_loss`, `protocol::proto_041_full_frame_after_attach_and_events_lost` | pass |
| REQ-EVT-003 | femux-daemon `bus::tests::late_subscriber_replays_since`; femux-test `events::evt_003_replay_since` | pass |
| REQ-EVT-004 | femux-test `events::evt_004_pane_metadata` | pass |
| REQ-LIFE-001 | femux-cli `binary::life_001_sigterm_hups_panes_and_exits`, `binary::acceptance_0_3_kill_the_daemon_restart_and_the_layout_returns` (with restore) | pass |
| REQ-LIFE-002 | femux-test `lifecycle::life_002_exit_with_last_session`, `lifecycle::life_002_keep_alive`, `lifecycle::life_002_the_request_that_ends_the_daemon_is_answered`, `lifecycle::life_002_exit_when_the_last_shell_exits`; femux-cli `binary::life_002_kill_of_the_last_session_succeeds` | pass |
| REQ-PROTO-001 | femux-test `protocol::proto_001_socket_and_directory_modes`; femux-proto `tests::socket_dirs` | pass |
| REQ-PROTO-002 | femux-daemon `server::tests::other_uids_are_refused`; femux-test `protocol::proto_002_same_uid_peer_is_served` | pass |
| REQ-PROTO-003 | femux-test `protocol::proto_003_no_tcp_listener` (Linux) | pass |
| REQ-PROTO-004 | femux-proto `tests::frame_roundtrip_and_classification`, `tests::oversized_frames_rejected`; femux-test `protocol::proto_004_oversized_frame_closes_connection` | pass |
| REQ-PROTO-010 | femux-proto `schema::generated_kinds_match_schema` | pass |
| REQ-PROTO-011 | femux-proto `tests::frame_roundtrip_and_classification`; femux-test `protocol::proto_011_ids_and_kinds` | pass |
| REQ-PROTO-012 | femux-proto `tests::unknown_kind_and_fields`; femux-test `protocol::proto_012_unknown_kinds_and_fields` | pass |
| REQ-PROTO-020 | femux-test `protocol::proto_020_missing_feature_loses_action_not_connection` | pass |
| REQ-PROTO-021 | femux-test `protocol::proto_021_major_version_mismatch_closes` | pass |
| REQ-PROTO-030 | femux-vt `input::tests::*`; femux-test `query::qry_003_panes_get_encoded_input_only`, `acceptance::create_split_ls_detach_reattach` | pass |
| REQ-PROTO-040 | femux-test `protocol::proto_040_one_unacked_frame_coalesces` | pass |
| REQ-PROTO-041 | femux-test `protocol::proto_041_full_frame_after_attach_and_events_lost` | pass |
| REQ-BUILD-001 | femux-test `repo::build_001_pinned_zig_build`; CI `cargo build` | pass |
| REQ-BUILD-002 | femux-test `repo::build_002_rust_is_pinned` | pass |
| REQ-BUILD-003 | femux-test `repo::build_003_ci_runs_lint_and_tests` | pass |
| REQ-TEST-003 | femux-proto `schema::every_message_matches_its_schema_both_ways`, `schema::invalid_bodies_are_rejected_by_schema_and_decoder` | pass |
| REQ-TEST-001 | femux-test `acceptance::create_split_ls_detach_reattach` (uses `screen` and `screen_text`) | pass |
| REQ-TEST-002 | femux-test `repo::test_002_every_requirement_is_mapped_to_tests_that_exist` | pass |
| Acceptance (0.1.0) | femux-test `acceptance::create_split_ls_detach_reattach`; bare viewer: femux-client `viewer::tests::*`, femux-cli `binary::arch_004_plain_femux_starts_a_daemon_and_attaches` | pass |

## 0.2.0

| Requirement | Tests | Status |
| --- | --- | --- |
| REQ-UI-001 | femux-client `ui_modes::ui_001_three_modes` | pass |
| REQ-UI-002 | femux-client `ui_modes::ui_002_prefix_is_one_shot_and_configurable`, `keys::tests::*`, `bindings::tests::every_default_binding_of_spec_5_1_exists`, `app::tests::a_bound_prefix_action_sends_the_prefix_itself` | pass |
| REQ-UI-003 | femux-client `ui_overlays::ui_003_which_key_shows_after_the_delay`; femux-plugin-which-key `tests::groups_stay_together_in_columns`, `tests::long_lines_are_clipped_to_their_column`, `tests::groups_are_cut_into_even_columns_in_order`, `tests::only_in_prefix_mode` | pass |
| REQ-UI-004 | femux-client `ui_modes::ui_004_prefixless_nav_is_off_by_default` | pass |
| REQ-UI-010 | femux-daemon `layout::tests::master_and_scroll_schemes_follow_pane_order`; femux-test `scheme::ui_010_schemes_change_the_geometry`; femux-client `ui_layout::ui_010_preselection_places_the_next_split` | pass |
| REQ-UI-011 | femux-client `ui_floats::ui_011_floats_render_above_tiles_and_follow_the_mouse`; femux-test `session::sess_002_layout_tree_nodes` (floats beside the tree) | pass |
| REQ-UI-043 | femux-client `ui_overlays::ui_043_palette_fuzzy_searches_actions_and_cli_commands`, `render::tests::runs_render_like_cells_and_boxes_fit_tiny_terminals` | pass |
| REQ-UI-020 | femux-client `ui_tabs::ui_020_tab_strip_shows_running_urgent_and_zoom`, `model::tests::tabs_are_inserted_at_the_daemons_index` | pass |
| REQ-UI-021 | femux-client `ui_tabs::ui_021_title_precedence`; femux-daemon `state::State::tab_title` via femux-test `session::*` | pass |
| REQ-UI-050 | femux-client `tests::paint_writes_only_the_diff_inside_synchronized_output`, `probe::tests::parses_answers_and_keeps_the_rest` | pass |
| REQ-UI-051 | femux-client `theme::tests::picks_by_name_then_background_then_mode`, `theme::tests::plugin_palettes_win_and_their_errors_fall_back`, `probe::tests::parses_answers_and_keeps_the_rest`; femux-plugin-theme `tests::*` | pass |
| REQ-UI-052 | femux-client `graphics::tests::ui_052_placements_are_offset_and_clipped`, `graphics::tests::put_commands_crop_the_source_to_the_visible_cells`, `ui_graphics::gfx_001_images_reach_the_host_at_the_pane_position` | pass |
| REQ-UI-053 | femux-client `ui_mouse::ui_053_mouse_focuses_forwards_and_can_be_disabled` | pass |
| Acceptance (0.2.0) | femux-client `acceptance::all_default_bindings_work`, `acceptance::copy_mode_search_selects_and_yanks`; femux-cli `binary::arch_004_plain_femux_starts_a_daemon_and_attaches` (daily driver on a PTY) | pass |
| REQ-UI-012 | femux-cli `cli::ui_012_layout_templates_save_load_list_export`, `layouts::tests::nodes_roundtrip_through_json` | pass |
| REQ-CLI-001 | femux-cli `cli::cli_001_every_subcommand_has_json` | pass |
| REQ-CLI-002 | femux-cli `cli::cli_002_commands_default_to_the_current_pane`; femux-test `session::sess_001_hierarchy_and_unique_names` (`session.tabs`) | pass |
| REQ-CLI-003 | femux-cli `cli::cli_003_completions_come_from_the_definition` | pass |
| REQ-AGT-005 (install/uninstall; detection is 0.5.0) | femux-cli `cli::integration_install_hook_and_uninstall`, `integration::tests::*` | pass |
| Plugins `clipboard`, `shell-integration`, `which-key` | femux-cli `cli::plugin_subcommands_and_config_bindings`; femux-client `acceptance::copy_mode_search_selects_and_yanks` (OSC 52 + clipboard.set), `ui_overlays::ui_003_which_key_shows_after_the_delay` | pass |
| REQ-PLUG-001 | femux-test `repo::plug_001_plugins_are_feature_gated_crates` | pass |
| REQ-PLUG-002 | femux-plugin `daemon_plugin::plug_002_daemon_plugin_subscribes_and_writes_metadata`; femux-client `bindings::tests::plugin_bindings_join_the_tables`, `app::tests::yank_echoes_are_not_replayed_to_the_host`; femux-plugin-which-key `tests::*`; femux-plugin-clipboard `tests::*`; femux-plugin-shell-integration `tests::*` | pass |
| REQ-PLUG-003 | femux-test `repo::plug_003_plugins_depend_on_the_protocol_crates_only`, `repo::arch_002_clients_and_plugins_use_the_protocol_only` | pass |
| REQ-PLUG-004 | femux-test `repo::plug_004_built_in_list_matches_crates_and_milestones` | pass |

## 0.3.0

| Requirement | Tests | Status |
| --- | --- | --- |
| REQ-CFG-003 | femux-config `tests::cfg_003_unknown_keys_are_errors_with_lines`, `tests::example_config_is_exactly_the_defaults`; femux-cli `cli::cfg_003_config_check_rejects_unknown_keys_with_lines` | pass |
| REQ-STORE-001 | femux-daemon `store::tests::store_001_002_snapshot_roundtrip_wal_and_mode` | pass |
| REQ-STORE-002 | femux-daemon `store::tests::store_001_002_snapshot_roundtrip_wal_and_mode`; femux-test `store::store_004_sessions_come_back_with_their_ids_layout_and_marks` | pass |
| REQ-STORE-003 | femux-test `store::store_003_snapshots_follow_layout_changes_and_a_dirty_tick`; femux-daemon `logind::tests::*` (logind: best effort) | pass |
| REQ-STORE-004 | femux-test `store::store_004_sessions_come_back_with_their_ids_layout_and_marks`, `store::store_004_restore_is_off_by_default` | pass |
| REQ-STORE-005 | femux-test `store::store_005_reruns_are_staggered` | pass |
| REQ-STORE-006 | femux-test `store::store_006_scrollback_is_opt_in`; femux-daemon `persist::tests::history_bytes_redraw_text_and_styles`, `store::tests::store_001_002_snapshot_roundtrip_wal_and_mode` (compressed) | pass |
| REQ-STORE-007 | femux-daemon `store::tests::store_007_unloadable_files_are_backed_up_never_overwritten`; femux-test `store::store_007_a_bad_store_is_backed_up_and_the_daemon_starts` | pass |
| REQ-STORE-008 | femux-client `app::tests::store_008_restored_panes_have_a_dashed_border_until_a_command_runs`; femux-test `store::store_004_sessions_come_back_with_their_ids_layout_and_marks` (daemon mark) | pass |
| `femux reload` (ADR-013) | femux-test `store::server_reload_applies_the_config_or_changes_nothing`; femux-cli `cli::reload_applies_the_config_to_the_running_daemon`; femux-client `app::tests::config_reloaded_asks_for_the_config_and_applies_it`, `app::tests::a_reload_that_moves_the_bar_keeps_the_view`; femux-plugin-notify `reload::notify_actions_follow_a_reload` | pass |
| REQ-CFG-001 | femux-config `tests::session_files_list_tabs_then_plain_shells`; femux-cli `cli::cfg_001_002_launch_from_a_file_and_from_flags`; femux-plugin-launcher `tests::cfg_002_flags_build_the_same_session_as_a_file` | pass |
| REQ-CFG-002 | femux-cli `cli::cfg_001_002_launch_from_a_file_and_from_flags`; femux-plugin-launcher `tests::*` | pass |
| Plugin `launcher` | femux-cli `cli::cfg_001_002_launch_from_a_file_and_from_flags`; femux-test `repo::plug_003_plugins_depend_on_the_protocol_crates_only` | pass |
| Acceptance (0.3.0) | femux-cli `binary::acceptance_0_3_kill_the_daemon_restart_and_the_layout_returns`, `cli::cfg_001_002_launch_from_a_file_and_from_flags` | pass |

## 0.4.0

| Requirement | Tests | Status |
| --- | --- | --- |
| REQ-UI-030 | femux-client `ui_bar::ui_030_one_bar_at_the_top_or_bottom`, `ui_bar::ui_030_a_short_row_gives_from_the_right_first`, `layout::tests::ui_030_one_bar_at_the_top_or_bottom_and_the_panes_the_rest` | pass |
| REQ-UI-031 | femux-client `ui_bar::ui_031_modules_come_from_plugins_in_config_order_on_their_interval` | pass |
| REQ-UI-032 | femux-plugin-infobar `tests::*`; femux-client `ui_bar::acceptance_0_10_one_bar_with_every_built_in_module` | pass |
| REQ-UI-033 | femux-client `ui_bar::ui_033_notifications_show_while_their_pane_is_hidden`; femux-test `notify::notify_post_is_relayed_to_the_panes_session` | pass |
| Plugin `infobar` | femux-plugin-infobar `tests::*`; femux-client `ui_bar::*` | pass |
| REQ-UI-040 | femux-client `ui_nav::ui_040_session_navigator_lists_attaches_renames_creates_and_kills`, `nav::tests::ui_040_sessions_expand_to_tabs_and_filter`; femux-test `notify::last_activity_follows_output_and_input` | pass |
| REQ-UI-041 | femux-client `ui_nav::ui_041_pane_navigator_previews_panes_live_and_goes_to_them`, `nav::tests::ui_041_panes_list_every_pane_and_preview_the_selection` | pass |
| REQ-UI-042 | femux-client `ui_panel::ui_042_the_panel_shows_folds_focuses_and_resizes` (the side nav became the panel in 0.10.0) | pass |
| Plugin `theme` | femux-plugin-theme `tests::bundled_themes_by_name`, `tests::files_override_a_base_and_reject_unknown_keys`; femux-client `theme::tests::plugin_palettes_win_and_their_errors_fall_back` | pass |
| Acceptance (0.4.0) | femux-client `ui_bar::acceptance_0_10_one_bar_with_every_built_in_module`, `ui_nav::*` | pass |

## 0.5.0

| Requirement | Tests | Status |
| --- | --- | --- |
| REQ-AGT-001 | femux-plugin-agents `detect::agt_001_a_hook_state_is_tier_one_and_gets_source_and_since`, `detect::agt_001_osc_progress_and_private_reports_are_tier_one` | pass |
| REQ-AGT-002 | (reading the process is Linux only) femux-plugin-agents `detect::agt_002_a_process_waiting_on_the_tty_is_blocked_then_exited_then_idle`, `procfs::tests::*` | pass |
| REQ-AGT-003 | femux-plugin-agents `detect::agt_003_heuristics_judge_silence_after_output_by_the_last_line`, `detect::agt_003_heuristics_stay_quiet_once_tier_one_spoke`, `detect::tests::agt_003_only_an_open_question_is_a_question` | pass |
| REQ-AGT-004 | femux-plugin-agents `tier::tests::agt_004_higher_tiers_override_and_lower_ones_wait_out_the_hold`, `detect::agt_004_a_lower_tier_waits_out_the_hold_and_needs_something_new` | pass |
| REQ-AGT-005 | femux-cli `cli::integration_install_hook_and_uninstall`, `agents::agent_wait_returns_when_the_claude_code_hook_reports_done` | pass |
| REQ-TEST-006 | femux-plugin-agents `detect::*` | pass |
| SPEC §9.3 `femux agent …` | femux-cli `agents::agent_wait_returns_when_the_claude_code_hook_reports_done`, `agents::agent_list_and_explain_show_state_source_and_evidence`, `agents::agent_prompt_types_text_and_enter`, `cli::cli_001_every_subcommand_has_json` | pass |
| REQ-UI-044 | femux-client `ui_inbox::ui_044_inbox_jumps_and_answers_across_sessions`, `inbox::tests::ui_044_lists_blocked_error_done_across_sessions` | pass |
| REQ-NOTIFY-001 | femux-plugin-notify `tests::notify_001_sound_bell_and_desktop_become_host_effects`, `notify::notify_001_agent_states_and_exits_become_notifications`, `notify::notify_001_webhooks_post_json`; femux-client `host::tests::*`; femux-cli `notify::notify_test_posts_a_notification` | pass |
| REQ-NOTIFY-002 | femux-plugin-notify `tests::notify_002_only_when_hidden_skips_shown_panes`, `notify::notify_002_only_when_hidden_webhooks_skip_shown_panes`; femux-client `notify::notify_002_003_the_client_acts_on_posted_events_unless_shown` | pass |
| REQ-NOTIFY-003 | femux-client `notify::notify_002_003_the_client_acts_on_posted_events_unless_shown` | pass |
| 0.5.0 acceptance | femux-cli `agents::agent_wait_returns_when_the_claude_code_hook_reports_done`; femux-client `notify::chime_plays_when_the_hook_reports_done` | pass |
| REQ-PLUG-002 (plugin ticks, responses, CLI events) | femux-plugin-agents `detect::*`; femux-cli `agents::*` | pass |

## 0.6.0

| Requirement | Tests | Status |
| --- | --- | --- |
| REQ-PROTO-010 (ADR-020 plugin.publish/plugin.data) | femux-test `plugin::plugin_data_reaches_every_subscriber`, `protocol::*` | pass |
| REQ-PROTO-003 | femux-cli `remote::attach_over_ssh_runs_the_remote_session_and_detaches`, `remote::forwarded_socket_attach`, `remote::a_dropped_link_reconnects_and_the_session_survives`; femux-client `remote::tests::ssh_commands_use_openssh_with_keepalives` | pass |
| REQ-SEC-007 | femux-cli `remote::remote_notifications_play_on_the_client` | pass |
| REQ-UI-032 (`remote:` modules) | femux-client `ui_bar::ui_032_remote_modules_show_the_daemon_hosts_values`; femux-plugin-hosts `tests::*` | pass |
| `femux hosts add\|list\|rm` | femux-cli `remote::hosts_add_list_rm`; femux-config `tests::hosts_file_roundtrips_and_resolves_raw_destinations` | pass |
| 0.6.0 acceptance | femux-cli `remote::attach_over_ssh_runs_the_remote_session_and_detaches` (attach over SSH), `remote::a_dropped_link_reconnects_and_the_session_survives` (detach survives link drop), `remote::remote_notifications_play_on_the_client` (remote notifications play locally) | pass |

## 0.6.1

| Requirement | Tests | Status |
| --- | --- | --- |
| REQ-UI-010 (`[layout] scheme`, `gaps`) | femux-daemon `layout::tests::gaps_widen_every_separator_and_give_way_when_space_is_short`; femux-test `scheme::layout_config_sets_the_scheme_and_gaps`; femux-client `render::tests::borders_run_down_the_middle_of_gaps` | pass |
| REQ-UI-051 (background before mode 2031, colors from the terminal) | femux-client `theme::tests::picks_by_name_then_background_then_mode`, `theme::tests::terminal_theme_takes_the_hosts_colors` | pass |
| REQ-UI-021 (shell titles) | femux-client `ui_tabs::ui_021_title_precedence`, `ui_tabs::ui_020_tab_strip_shows_running_urgent_and_zoom`, `nav::tests::ui_021_navigator_tab_titles_match_the_tab_strip` | pass |
| REQ-UI-030 (padding, no TERMINAL label or prefix hint) | femux-client `ui_bar::ui_030_one_bar_at_the_top_or_bottom` | pass |

## 0.7.0

| Requirement | Tests | Status |
| --- | --- | --- |
| REQ-PROTO-010 (ADR-021 images) | femux-proto `schema::*`; femux-test `graphics::*` | pass |
| REQ-GFX-001 | femux-vt `graphics::tests::gfx_001_images_and_placements_are_parsed_per_terminal`, `graphics::tests::png_payloads_are_decoded_to_rgba`, `graphics::tests::icat_style_query_and_temp_file_transfer_work`, `graphics::tests::unicode_placeholders_become_placements`, `placeholder::tests::*`, `sixel::tests::the_scanner_replaces_sixels_even_across_reads` (shm names), `graphics::tests::mpv_style_shared_memory_frames_load_and_free_the_name`; femux-daemon `pty::tests::winsize_carries_pixels_from_the_cell_size`; femux-test `graphics::gfx_001_003_placements_reach_clients_and_survive_reattach`, `graphics::gfx_001_the_pty_reports_the_clients_cell_size_in_pixels`; femux-client `graphics::tests::gfx_001_images_are_read_once_transmitted_placed_and_deleted`, `ui_graphics::gfx_001_images_reach_the_host_at_the_pane_position`, `ui_graphics::gfx_001_unicode_placeholders_are_drawn_as_images`, `graphics::tests::shared_memory_and_zlib_transfers`, `graphics::tests::a_new_frame_goes_over_the_old_one_which_leaves_later`, `graphics::tests::overlapping_shared_memory_reads_drop_no_frame`, `probe::tests::parses_answers_and_keeps_the_rest`, `probe::tests::parses_answers_and_keeps_the_rest`; femux-test `graphics::yazi_previews_show_up_as_placements` (where yazi is installed), `graphics::image_reads_through_shared_memory_and_zlib`; femux-cli `remote::remote_images_reach_the_host_compressed` | pass |
| REQ-GFX-002 | femux-vt `sixel::tests::*`, `graphics::tests::gfx_002_sixels_become_images_at_the_cursor` | pass |
| REQ-GFX-003 | femux-test `graphics::gfx_001_003_placements_reach_clients_and_survive_reattach` | pass |
| REQ-GFX-004 | femux-vt `graphics::tests::gfx_004_image_memory_is_capped_and_old_images_go_first` | pass |
| Plugin `graphics` (`femux graphics list`) | femux-cli `graphics::graphics_list_shows_the_images_a_pane_holds`, `cli::cli_001_every_subcommand_has_json`; femux-plugin-graphics `tests::*` | pass |
| 0.7.0 acceptance | femux-test `graphics::acceptance_mpv_plays_into_a_pane` (`mpv --vo=kitty`, where mpv is installed), femux-vt `graphics::tests::icat_style_query_and_temp_file_transfer_work` (icat's query and temp-file transfer), femux-test `graphics::gfx_001_003_placements_reach_clients_and_survive_reattach` (images survive reattach) | pass |

## 0.8.0

| Requirement | Tests | Status |
| --- | --- | --- |
| REQ-PROTO-010 (ADR-022 tab flags, mark removal, pane.output) | femux-test `tabflags::*`; femux-proto `schema::*` | pass |
| REQ-SESS-004 (marks overlay) | femux-client `ui_marks_floats::sess_004_marks_overlay_lists_jumps_and_deletes`; femux-test `tabflags::marks_can_be_cleared` | pass |
| REQ-UI-011 (scratch, hidden and cycled floats) | femux-client `ui_marks_floats::ui_011_scratch_float_hides_shows_and_cycles`; femux-test `tabflags::hidden_floats_leave_the_frame_and_the_focus` | pass |
| REQ-PLUG-004 `git` 0.8 (worktree tabs) | femux-cli `plugins08::git_worktree_tabs_open_list_and_go`; `cli::cli_001_every_subcommand_has_json` | pass |
| REQ-PLUG-004 `broadcast` 0.8 | femux-cli `plugins08::broadcast_on_types_into_every_pane`; femux-client `ui_marks_floats::broadcast_and_record_toggles`; femux-test `tabflags::*` | pass |
| REQ-PLUG-004 `recorder` 0.8 | femux-cli `plugins08::recordings_are_asciinema_casts`; femux-plugin-recorder `casts_are_asciinema_v2_and_keep_utf8_whole` | pass |
| 0.8.0 acceptance: worktree tabs, broadcast typing, asciinema recording | femux-cli `plugins08::*` | pass |

## 0.8.1

| Requirement | Tests | Status |
| --- | --- | --- |
| REQ-UI-030 (`session <name>` chip, `tab 2/5` module, `main` default) | femux-client `ui_bar::ui_030_one_bar_at_the_top_or_bottom`, `ui_bar::acceptance_0_10_one_bar_with_every_built_in_module`, `ui_bar::ui_032_remote_modules_show_the_daemon_hosts_values`; femux-cli `remote::*` | pass |
| REQ-UI-040 (sessions listed as sessions, rows named by kind) | femux-client `nav::tests::ui_040_sessions_expand_to_tabs_and_filter`, `ui_nav::ui_040_session_navigator_lists_attaches_renames_creates_and_kills` | pass |
| REQ-UI-041 (pane navigator) | femux-client `nav::tests::ui_041_panes_list_every_pane_and_preview_the_selection`, `ui_nav::ui_041_pane_navigator_previews_panes_live_and_goes_to_them` | pass |
| REQ-UI-002 (re-keyed prefix table: `s`/`w` navigators, `S` new session, `-`/`|` splits, `e` swap, `p`/`N` previous tab, `o`/`O` floats, `space` sticky normal, `esc` cancels) | femux-client `bindings::tests::every_default_binding_of_spec_5_1_exists`, `ui_modes::ui_002_prefix_is_one_shot_and_configurable`, `acceptance::*`, `ui_nav::*`, `ui_marks_floats::ui_011_scratch_float_hides_shows_and_cycles`; femux-cli `cli::cli_001_every_subcommand_has_json`, `config::tests::example_config_feeds_the_client`; femux-config `tests::example_config_is_exactly_the_defaults` | pass |
| REQ-UI-043 (no root key by default; `[keys.root]` restores `ctrl+p`) | femux-client `ui_overlays::ui_043_palette_fuzzy_searches_actions_and_cli_commands`, `bindings::tests::every_default_binding_of_spec_5_1_exists` | pass |
| REQ-UI-040 (`prefix S` names and starts a session) | femux-client `ui_nav::ui_040_prefix_shift_s_names_and_starts_a_session` | pass |
| REQ-UI-002 (`docs/prefixes.md` matches the default bindings) | femux-cli `plugins::tests::prefixes_doc_matches_the_default_bindings` | pass |

## 0.9.0

| Requirement | Tests | Status |
| --- | --- | --- |
| REQ-PROTO-010 (ADR-023 cursor blink, frame mouse mode, pane.passthrough) | femux-test `adr023::frames_carry_cursor_blink_and_mouse_mode`; femux-proto `schema::*` | pass |
| REQ-SEC-002 | femux-vt `tests::clipboard_writes_are_reported`, `tests::clipboard_reads_are_served_from_the_given_text_only`; femux-test `security::sec_002_clipboard_reads_need_read_allow` | pass |
| REQ-SEC-004 | femux-vt `tests::dcs_sequences_pass_through_only_when_on`; femux-test `security::sec_004_dcs_passthrough_is_opt_in`; femux-client `app::tests::passthrough_is_written_for_shown_panes_only` | pass |
| REQ-VT-002 (host cursor shape and blink follow the focused pane) | femux-client `ui_cursor::vt_002_the_host_cursor_follows_the_pane`, `tests::paint_sets_the_cursor_shape_when_it_changes`; femux-test `adr023::frames_carry_cursor_blink_and_mouse_mode` | pass |
| REQ-UI-053 (drag selects, release copies; mouse-tracking panes get the drag unless shift) | femux-client `ui_mouse::ui_053_drag_selects_and_release_copies`, `ui_mouse::ui_053_mouse_focuses_forwards_and_can_be_disabled`; femux-test `adr023::frames_carry_cursor_blink_and_mouse_mode` | pass |

## 0.10.0

| Requirement | Tests | Status |
| --- | --- | --- |
| REQ-UI-030 (one bar at top or bottom; `[bar]` replaces `[infobar]` and `[tabs]`; bare-name chip; a short row gives from the right) | femux-client `ui_bar::ui_030_one_bar_at_the_top_or_bottom`, `ui_bar::ui_030_a_short_row_gives_from_the_right_first`, `layout::tests::ui_030_one_bar_at_the_top_or_bottom_and_the_panes_the_rest`, `app::tests::the_session_chip_is_the_bare_name_unless_it_is_a_number`; femux-config `tests::replaced_sections_name_their_replacement`, `tests::example_config_is_exactly_the_defaults` | pass |
| REQ-UI-020 (the tabs are the middle of the bar) | femux-client `ui_tabs::ui_020_tab_strip_shows_running_urgent_and_zoom`, `ui_tabs::ui_021_title_precedence`, `ui_mouse::ui_053_mouse_focuses_forwards_and_can_be_disabled` | pass |
| REQ-UI-031/032 (one `modules` list; short forms) | femux-client `ui_bar::ui_031_modules_come_from_plugins_in_config_order_on_their_interval`, `ui_bar::acceptance_0_10_one_bar_with_every_built_in_module`; femux-plugin-infobar `tests::*`; femux-plugin-hosts `tests::*` | pass |
| REQ-UI-042 (the panel: `workspace` and `agents`, folding, focus, answers, drag; `[panel]`) | femux-client `ui_panel::ui_042_the_panel_shows_folds_focuses_and_resizes`, `ui_panel::ui_042_panel_config_opens_it_at_its_width`, `panel::tests::branches_and_elapsed_times_read_compactly`, `layout::tests::ui_030_one_bar_at_the_top_or_bottom_and_the_panes_the_rest`, `acceptance::all_default_bindings_work`; femux-cli `plugins::tests::prefixes_doc_matches_the_default_bindings` | pass |

## 0.11.0

| Requirement | Tests | Status |
| --- | --- | --- |
| REQ-UI-046 | femux-client `ui_menu::*`, `menu::tests::*` (context menu on a pane or a tab at the pointer; keys, hover and clicks; right clicks to mouse-tracking panes or ones given them, shift opens it anyway; off with `mouse = false`) | pass |
| REQ-UI-045 | femux-client `ui_help::ui_045_help_scrolls_filters_and_closes`, `help::tests::*`, `acceptance::all_default_bindings_work`; femux-cli `plugins::tests::prefixes_doc_matches_the_default_bindings` (help: grouped, folded, scrolling and filterable at four fifths of the height; q, esc, ? or a click outside close it; `docs/prefixes.md` from the same rows) | pass |
| REQ-UI-044 (0.11.0: a row says the agent's last line above its prompt and footer, not the footer) | femux-client `inbox::tests::ui_044_said_line_skips_the_prompt_footer_and_rules`, `ui_inbox::*`, `ui_panel::*` | pass |
| REQ-AGT-002 (0.11.0: a tty read is blocked; an event-loop wait is read off the screen, a selected choice or yes/no blocked, else done; evidence kept current) | femux-plugin-agents `detect::agt_002_an_event_loop_wait_is_read_off_the_screen`, `detect::agt_002_a_process_waiting_on_the_tty_is_blocked_then_exited_then_idle`, `detect::tests::agt_002_the_screen_tells_an_idle_agent_from_a_waiting_one`, `procfs::tests::stat_state_after_the_command_name` | pass |
| REQ-AGT-004 (0.11.0: past the hold, a lower tier needs new output or a new foreground process) | femux-plugin-agents `tier::tests::agt_004_higher_tiers_override_and_lower_ones_wait_out_the_hold`, `detect::agt_004_a_lower_tier_waits_out_the_hold_and_needs_something_new` | pass |

## 0.11.1

| Requirement | Tests | Status |
| --- | --- | --- |
| REQ-LOG-001 | femux-log `tests::log_001_one_file_mode_0600_in_a_0700_dir_with_whole_lines`, `tests::log_001_big_records_are_cut_and_the_file_rotates`; femux-cli `logging::log_001_every_process_appends_to_one_file_per_server` (one JSON Lines file per server, 0600 in 0700, whole lines across writers, big records cut, rotation) | pass |
| REQ-LOG-002 | femux-log `tests::log_002_record_shape`, `time::tests::formats_known_instants` (record shape) | pass |
| REQ-LOG-003 | femux-log `tests::log_003_levels_filter_and_switch`; femux-cli `debug::tests::log_003_debug_requests_parse`, `logging::log_003_without_debug_only_warnings_and_errors_are_written`, `logging::log_003_debug_on_and_off_switch_a_running_daemon`, `logging::log_003_femux_debug_env_and_config_level`; femux-proto `schema::*`; femux-config `tests::example_config_is_exactly_the_defaults`; femux-client `ui_debug::log_003_the_bar_says_debug_while_the_daemon_is_in_debug_mode` (levels; `--debug`, `$FEMUX_DEBUG`, `[debug] level`, `femux debug on`, `off` and `status`; `server.debug`, ADR-024) | pass |
| REQ-LOG-004 | femux-log `tests::log_004_programs_lose_their_arguments_and_assignments`; femux-daemon `logging::tests::log_004_trace_bodies_keep_secrets_out`; femux-plugin-notify `tests::log_004_webhooks_are_logged_by_host`; femux-cli `logging::log_004_no_record_holds_typed_text_output_clipboard_or_arguments` (no typed text, output, clipboard, payloads, env values or arguments; webhooks by host) | pass |
| REQ-LOG-005 | femux-log `tests::log_005_panics_are_logged`; femux-cli `logging::log_005_the_catalog_reaches_the_log` (the event catalog, panics in every mode) | pass |
| REQ-LOG-006 | femux-log `metrics::tests::log_006_histograms_report_percentiles_and_reset`, `tests::log_006_metrics_records_carry_counters_timings_and_readings`; femux-cli `logging::log_006_debug_mode_writes_metrics` (`metrics` in debug mode only) | pass |
| REQ-LOG-007 | femux-cli `logging::log_007_snapshot_writes_the_state_as_one_record`; femux-client `ui_debug::log_007_the_palette_offers_debug_snapshot` (`femux debug snapshot`, the palette's `debug snapshot`) | pass |
| REQ-LOG-008 | femux-cli `debug::tests::log_008_filters_globs_and_durations`, `logging::log_008_tail_filters_and_passes_json_through` (`femux debug tail`) | pass |

## 0.11.3

| Requirement | Tests | Status |
| --- | --- | --- |
| REQ-PLUG-004 (`git`: worktrees never nest; `git rm` refuses one that holds another) | femux-cli `plugins08::git_worktrees_do_not_nest_and_rm_keeps_a_nested_one` | pass |
| REQ-PTY-006 (a variable that is not UTF-8; a panicking request fails alone) | femux-cli `binary::pty_006_an_environment_that_is_not_utf8_starts_panes`; femux-daemon `daemon::tests::a_panicking_request_fails_alone_and_leaves_the_lock_usable` | pass |
| REQ-PTY-004 (a pane with no process yet refuses signals) | femux-daemon `pty::tests::signals_never_go_to_the_daemons_own_group`; femux-test `store::store_005_reruns_are_staggered` | pass |
| REQ-UI-051 (themes without truecolor) | femux-client `theme::tests::ui_051_themes_stay_readable_in_256_colors`, `theme::tests::nearest_palette_entries` | pass |
| REQ-UI-040 (refused names are reported; the client stays on its session) | femux-client `ui_nav::ui_040_a_refused_rename_or_new_session_says_so` | pass |
| REQ-STORE-004 (a partial restore keeps a copy; an unopenable store is logged) | femux-test `store::store_004_a_partial_restore_keeps_a_copy_of_the_store`; femux-cli `logging::store_001_a_store_that_cannot_be_opened_is_logged` | pass |
| REQ-UI-044, REQ-UI-042 (0.11.3: answers fit the question on screen; `n` never confirms a menu) | femux-client `inbox::tests::ui_044_answers_fit_what_the_screen_asks`, `ui_inbox::*`, `ui_panel::ui_042_the_panel_shows_folds_focuses_and_resizes` | pass |

## 0.11.4

| Requirement | Tests | Status |
| --- | --- | --- |
| REQ-LIFE-001 (a panic in a background task: still serving, state still saved) | femux-test `session::life_001_a_panic_holding_a_lock_does_not_stop_the_daemon`; femux-daemon `sync::tests::a_task_that_panics_starts_again_until_it_returns`, `daemon::tests::a_panicking_request_fails_alone_and_leaves_the_lock_usable` | pass |
| REQ-LOG-001, REQ-LOG-007 (big records keep what fits; big snapshots come in parts) | femux-log `tests::log_001_a_big_record_keeps_what_fits`, `tests::log_001_big_records_are_cut_and_the_file_rotates`; femux-cli `logging::log_007_a_big_snapshot_is_written_in_parts` | pass |
| REQ-ARCH-004 (a daemon that cannot start says why) | femux-cli `binary::arch_004_a_daemon_that_cannot_start_says_why` | pass |
| REQ-CLI-001 (`keys` knows plugin keys and `prefix z`) | femux-cli `cli::cli_001_every_subcommand_has_json` | pass |
| REQ-UI-040, REQ-UI-041 (navigators open where you are) | femux-client `ui_nav::ui_040_navigators_open_on_the_attached_session_and_pane` | pass |
| REQ-UI-043 (the palette scrolls) | femux-client `ui_overlays::ui_043_palette_scrolls_with_the_selection` | pass |

## 0.12.0

| Requirement | Tests | Status |
| --- | --- | --- |
| REQ-AGT-002, REQ-PTY-002 (agents by link name, script, pane command and config; exit on every platform; no state from before a restart) | femux-plugin-agents `detect::agt_002_a_binary_named_after_its_version_goes_by_its_link`, `detect::agt_002_an_agent_started_as_the_panes_command_is_tracked`, `detect::agt_002_an_agent_that_quits_is_exited_then_idle_and_forgotten`, `detect::agt_002_a_state_from_before_a_restart_is_forgotten`, `detect::tests::agt_002_agents_are_found_behind_interpreters_and_in_commands` | pass |
| REQ-AGT-001 (a state reported before the process is noticed) | femux-plugin-agents `detect::tests::agt_001_a_state_reported_before_the_process_is_noticed_stands` | pass |
| REQ-AGT-003, REQ-AGT-004 (menus with a footer, closing questions, an answered hook question) | femux-plugin-agents `detect::tests::agt_003_only_an_open_question_is_a_question`, `detect::agt_004_output_after_an_answered_hook_question_is_working` | pass |
| REQ-AGT-005 (current hook events, Codex hooks, `integration status`) | femux-cli `integration::tests::agt_005_states_derive_from_events`, `integration::tests::agt_005_old_hooks_are_outdated_and_replaced`, `cli::integration_install_hook_and_uninstall` | pass |
| REQ-AGT-004, REQ-AGT-005 (omp: extension, resume, `blocked` until answered) | femux-plugin-agents `detect::agt_004_an_agent_that_reports_answers_stays_blocked_until_it_does`; femux-cli `cli::integration_install_hook_and_uninstall` | pass |
| REQ-UI-013, REQ-UI-020 (pane headers, state borders, tab glyphs) | femux-client `ui_headers::ui_013_split_panes_say_which_agent_they_hold_and_its_state`; femux-test `scheme::layout_config_sets_the_scheme_and_gaps` | pass |
| REQ-UI-044, REQ-UI-042 (the question in the row; y/n only where they answer) | femux-client `inbox::tests::ui_044_a_question_is_shown_with_what_it_is_about`, `ui_panel::ui_042_the_panel_shows_folds_focuses_and_resizes` | pass |
| REQ-UI-050 (characters of disputed width) | femux-cli `paint::ui_050_no_character_leaves_others_behind`; femux-client `glyph::tests::*` | pass |
| REQ-UI-053 (a light crosses the copied selection) | femux-client `ui_mouse::ui_053_a_light_crosses_the_selection_when_it_is_copied` | pass |
| REQ-UI-032 (agents waiting in other sessions) | femux-client `ui_inbox::ui_032_agents_waiting_in_other_sessions_are_counted`; femux-plugin-infobar `tests::agents_and_notifications_render_from_the_context` | pass |
| REQ-CLI-004 | femux-plugin `address_tests::cli_004_addresses_name_a_pane_by_session_tab_and_number` | pass |
| REQ-CLI-005 | femux-cli `cli::cli_005_send_and_wait_drive_a_pane_by_its_address` | pass |
| REQ-PLUG-004 (`git tab` starts a command) | femux-cli `plugins08::git_worktree_tabs_open_list_and_go`; femux-plugin `address_tests::shell_line_quotes_only_what_a_shell_would_split` | pass |
| REQ-AGT-006 | femux-cli `agents::agt_006_agents_cut_off_by_a_restart_are_resumed`; femux-plugin-agents `resume_tests::agt_006_only_an_id_reaches_the_shell` | pass |

## After 0.12.0

| Requirement | Tests | Status |
| --- | --- | --- |
| REQ-VT-006 | femux-vt `tests::captures_title_and_cwd`; femux-test `vt::vt_006_title_and_cwd_captured` | pass |
| REQ-SEC-001 | femux-daemon `server::tests::other_uids_are_refused`; femux-client `remote::tests::ssh_commands_use_openssh_with_keepalives` | pass |
| REQ-SEC-003 | femux-client `ui_tabs::sec_003_titles_and_metadata_are_drawn_without_control_characters` | pass |
| REQ-SEC-005 | femux-daemon `pty::tests::env_filter_matches_names_and_prefixes`; femux-test `store::store_004_sessions_come_back_with_their_ids_layout_and_marks` | pass |
| REQ-TEST-004 | femux-vt `tests::writes_text_and_styles`, `tests::only_dirty_rows_are_copied`, `tests::resize_reshapes_grid` | pass |
| REQ-TEST-005 | femux-client `ui_headers::ui_013_split_panes_say_which_agent_they_hold_and_its_state`; femux-cli `paint::ui_050_no_character_leaves_others_behind` | pass |
| REQ-TEST-007 | femux-test `repo::test_007_spec_links_resolve_and_every_feature_is_mapped`, `repo::test_007_requirement_ids_are_defined_once`, `repo::test_007_decision_records_are_named_and_listed`, `repo::test_007_architecture_lists_every_crate`; femux-proto `schema::test_007_the_spec_lists_every_message_and_event`; femux-cli `plugins::tests::test_007_the_spec_lists_every_command` | pass |
