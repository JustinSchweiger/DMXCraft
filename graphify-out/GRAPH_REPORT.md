# Graph Report - DmxCraft  (2026-12-09)

## Corpus Check
- 201 files · ~418,367 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 22 file(s) not represented in the graph (top: (none) 5, .ttf 4, .ico 2)

## Summary
- 5701 nodes · 14599 edges · 244 communities (221 shown, 23 thin omitted)
- Extraction: 96% EXTRACTED · 4% INFERRED · 0% AMBIGUOUS · INFERRED: 609 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `7277ee7a`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- SoundPlayer
- library_panel.rs
- DmxOutput
- import.rs
- core/src/venue.rs
- programmer.rs
- SoundBoard
- steps
- fx.rs
- app/src/obs.rs
- profile_builder.rs
- ChannelRef
- replace_dialog.rs
- viz/library.rs
- jobs
- with
- vm116.rs
- OBS integration
- Timeline
- titlebar.rs
- Control
- Serialize
- Icon
- core/src/audio.rs
- rig.rs
- steps
- host
- tests.rs
- fx_ui.rs
- Note
- ofl/src/lib.rs
- missing_audio.rs
- views/touch.rs
- dmxcraft
- core/src/lib.rs
- ProfileBuilder
- Color32
- DMXCraft – UI guidelines
- system_fonts.rs
- FixtureAction
- scene_grid.rs
- replace.rs
- .end_frame
- ChannelRef
- render.rs
- DMXCraft – notes for AI assistants
- DmxCraftApp
- settings_window.rs
- replace/tests.rs
- toolbar.rs
- remote/mod.rs
- TouchLayout
- send_frame
- time_field.rs
- sync/mod.rs
- src/heads.rs
- props.rs
- network.rs
- OrbitCamera
- stage.rs
- Knob<'a>
- .show_items
- Timeline
- control/timeline.rs
- plan_replace
- steps
- fader.rs
- stage_canvas.rs
- app/src/audio.rs
- FixtureId
- feature.rs
- timeline/tests.rs
- app.rs
- motion.rs
- DeviceModel
- viz/mod.rs
- theme.rs
- autosave.rs
- AppState
- timecode.rs
- scene_import.rs
- Shuffle
- call
- MenuAction
- ShutterEffect
- devices.rs
- profile.rs
- text_field
- Toggle<'a>
- app.js
- runtime.rs
- ChannelKind
- textures.rs
- CapabilityKind
- pdf.rs
- udmx.rs
- MapPreset
- audio_triggers.rs
- qxf.rs
- profile_builder/heads.rs
- layout.rs
- pal
- paint_item
- Transform
- session
- Placement
- GroupMember
- show.rs
- Changelog
- duration
- snap.rs
- Designed
- patch_export.rs
- file_dialog.rs
- Object
- TouchKind
- crash.rs
- osc.rs
- convert.rs
- feedback.rs
- gltf_import.rs
- IconButton
- OutputKind
- Profile
- plan
- OutlineTab
- Command
- global.rs
- dialog.rs
- CurveShape
- updater.rs
- qlc-bundle.rs
- EffectKind
- Calibrate
- i18n/mod.rs
- mcp/src/venue.rs
- media.rs
- Theme
- control/tracking.rs
- enttec_pro.rs
- show.rs
- window.rs
- Clip
- Host
- FontId
- Function
- time_field.rs
- Tab
- Mode
- AudioPlayer
- text_dim
- UpdateState
- app/src/profiles.rs
- builtin_fixture_types
- advanced.rs
- audio_trigger_ui.rs
- FxHasher
- DeckState
- outline.rs
- changelog.rs
- drag.rs
- ev2.rs
- Problem
- server.rs
- mcp.rs
- patch_grid.rs
- .effects_tab
- Snapshot
- markers.rs
- src/tracking.rs
- midi.rs
- README.md
- tools.rs
- stage_editor.rs
- ClipAction
- plain
- engine.rs
- ClipContent
- scene_props.rs
- Obs
- Grip
- Keyboard and MIDI mapping
- AI assistant (MCP)
- 3D visualizer
- ColorPreset
- app/src/sound.rs
- PlanShape
- lock.rs
- FadeCurve
- SOUND tab
- super
- env
- OSC, tempo and timecode
- .feedback
- de.rs
- menu.rs
- Capability
- Dialog<'a>
- Touch surface
- Drag
- DmxFrame
- build-local-artifacts
- collect_values
- bridge.rs
- palettes.rs
- Value
- label_tokens
- apply
- Category
- ScenePropsView
- Easing
- fixture_settings.rs
- super
- TriggerBand
- Info
- UpdateBadge
- InstallKind
- BankScope
- ObsAction
- MatchRule
- LoopMode
- kinds
- FooterButton<'a>
- views/sound.rs
- look.rs
- announce
- plan.rs
- release.ps1
- desktop.rs
- pointer
- video_out.rs
- release-install.md
- with
- measure.rs
- mcp/src/profiles.rs
- Layer
- ViewCtx

## God Nodes (most connected - your core abstractions)
1. `Ui` - 323 edges
2. `Engine` - 299 edges
3. `t()` - 279 edges
4. `Show` - 242 edges
5. `AppState` - 145 edges
6. `Icon` - 122 edges
7. `ViewCtx` - 102 edges
8. `Timeline` - 91 edges
9. `ChannelKind` - 89 edges
10. `FixtureType` - 88 edges

## Surprising Connections (you probably didn't know these)
- `delete()` --calls--> `t()`  [INFERRED]
  crates/app/src/titlebar.rs → crates/app/src/i18n/mod.rs
- `modifier()` --calls--> `t()`  [INFERRED]
  crates/app/src/titlebar.rs → crates/app/src/i18n/mod.rs
- `angle_label()` --calls--> `t()`  [INFERRED]
  crates/app/src/viz/snap.rs → crates/app/src/i18n/mod.rs
- `grid_label()` --calls--> `t()`  [INFERRED]
  crates/app/src/viz/snap.rs → crates/app/src/i18n/mod.rs
- `alt_click()` --calls--> `fill()`  [INFERRED]
  crates/app/src/mapping/mod.rs → crates/app/src/i18n/mod.rs

## Import Cycles
- 1-file cycle: `crates/app/src/views/fixture_menu.rs -> crates/app/src/views/fixture_menu.rs`
- 1-file cycle: `crates/core/src/fixture.rs -> crates/core/src/fixture.rs`
- 2-file cycle: `crates/app/src/viz/panels.rs -> crates/app/src/viz/props.rs -> crates/app/src/viz/panels.rs`
- 2-file cycle: `crates/ofl/src/convert.rs -> crates/ofl/src/lib.rs -> crates/ofl/src/convert.rs`
- 2-file cycle: `crates/output/src/backends.rs -> crates/output/src/lib.rs -> crates/output/src/backends.rs`
- 2-file cycle: `crates/output/src/devices.rs -> crates/output/src/lib.rs -> crates/output/src/devices.rs`
- 2-file cycle: `crates/output/src/lib.rs -> crates/output/src/runtime.rs -> crates/output/src/lib.rs`
- 3-file cycle: `crates/ofl/src/convert.rs -> crates/ofl/src/lib.rs -> crates/ofl/src/profile.rs -> crates/ofl/src/convert.rs`
- 3-file cycle: `crates/output/src/backends.rs -> crates/output/src/lib.rs -> crates/output/src/runtime.rs -> crates/output/src/backends.rs`
- 3-file cycle: `crates/app/src/patch_export/pdf.rs -> crates/app/src/viz/faces.rs -> crates/app/src/ui/theme.rs -> crates/app/src/patch_export/pdf.rs`
- 4-file cycle: `crates/app/src/patch_export/pdf.rs -> crates/app/src/viz/faces.rs -> crates/app/src/viz/mod.rs -> crates/app/src/ui/theme.rs -> crates/app/src/patch_export/pdf.rs`

## Communities (244 total, 23 thin omitted)

### Community 1 - "library_panel.rs"
Cohesion: 0.14
Nodes (15): UserProfile, LibraryDrag, template(), builtin_types(), drag_ghost(), lib_index(), LibAction, Builder (+7 more)

### Community 2 - "DmxOutput"
Cohesion: 0.09
Nodes (7): NullOutput, RecordingOutput, DmxOutput, OutputConfig, OutputError, NotFound, Transfer

### Community 3 - "import.rs"
Cohesion: 0.12
Nodes (37): Item, address_wins_over_name_and_every_fixture_is_used_once(), by_name(), cv(), empty(), FixtureLink, FixtureMatch, FixtureMatchEntry (+29 more)

### Community 4 - "core/src/venue.rs"
Cohesion: 0.07
Nodes (19): load_file(), aiming_a_moving_head_inverts_its_direction(), Environment, fixture_folders_are_exclusive(), FixtureFolder, hang_below_nearest_truss(), IDENTITY, Material (+11 more)

### Community 5 - "programmer.rs"
Cohesion: 0.12
Nodes (31): ProgrammerMode, Blind, Edit, Live, kind_color(), category_list(), color_bar(), current() (+23 more)

### Community 6 - "SoundBoard"
Cohesion: 0.13
Nodes (11): Deck, DECKS, default_board_is_not_saved_and_old_shows_load(), file_name(), MIN_WIDTH, Pad, pad_grid_keeps_used_pads(), PAD_GRID_MAX (+3 more)

### Community 7 - "steps"
Cohesion: 0.09
Nodes (22): env, CARGO_TERM_COLOR, jobs, test, os, name, on, pull_request (+14 more)

### Community 8 - "fx.rs"
Cohesion: 0.14
Nodes (34): all_presets_render_every_beam(), apply(), apply_effect(), apply_effect_hold(), Beam, beams(), burst_width_widens_rings(), color_span() (+26 more)

### Community 9 - "app/src/obs.rs"
Cohesion: 0.15
Nodes (14): auth_matches_obs_websocket_example(), auth_response(), b64(), browser_mode_creates_the_browser_source_and_serves_the_page(), Catalog, connects_and_plays_video_block(), DRIFT_MS, engine() (+6 more)

### Community 10 - "profile_builder.rs"
Cohesion: 0.08
Nodes (33): fine_mark(), paint_symbol(), capability_fields(), card_row(), category_label(), check(), color_label(), FileJob (+25 more)

### Community 12 - "replace_dialog.rs"
Cohesion: 0.09
Nodes (22): dialog_keeps_its_size_and_replaces(), dim(), error_text(), function_row(), FUNCTION_W, locked_closes_the_dialog(), MAX_MOVES, Open (+14 more)

### Community 13 - "viz/library.rs"
Cohesion: 0.12
Nodes (17): BLACK, Builder, builtin(), builtins_insert_with_fresh_ids(), DARK, EXT, GREY, load_user() (+9 more)

### Community 14 - "jobs"
Cohesion: 0.17
Nodes (11): needs, runs-on, jobs, build-global-artifacts, name, on, pull_request, push (+3 more)

### Community 15 - "with"
Cohesion: 0.40
Nodes (11): steps, steps, steps, steps, steps, id, if, name (+3 more)

### Community 16 - "vm116.rs"
Cohesion: 0.08
Nodes (28): all_zero_frame_is_compressed(), COMPRESSED_SLOTS, DATA_SLOTS, devices(), encode_frame(), full_frame_uses_data_reports(), HID, key_of() (+20 more)

### Community 17 - "OBS integration"
Cohesion: 0.25
Nodes (7): Browser source, OBS actions, OBS integration, Setup, Sound of videos, Tips, Video blocks

### Community 18 - "Timeline"
Cohesion: 0.14
Nodes (3): linked_blocks_stay_together(), Marker, Timeline

### Community 19 - "titlebar.rs"
Cohesion: 0.12
Nodes (31): audio_control(), AudioInfo, clip(), delete(), HEIGHT, k(), levels(), load_meter() (+23 more)

### Community 20 - "Control"
Cohesion: 0.07
Nodes (32): default_feedback(), Overlay, add_find_and_json(), ButtonMode, Toggle, Value, Control, AudioFade (+24 more)

### Community 21 - "Serialize"
Cohesion: 0.08
Nodes (13): bx(), find_box(), mp4_duration_ms(), reads_mp4_length(), VideoOutput, Browser, Media, B64 (+5 more)

### Community 22 - "Icon"
Cohesion: 0.02
Nodes (85): Icon, AlignH, AlignV, ArrangeGrid, ArrangeRow, ArrowsH, Builder, Camera (+77 more)

### Community 23 - "core/src/audio.rs"
Cohesion: 0.06
Nodes (44): audio_segment(), analyze(), Analyzer, AudioGrid, AudioSegment, bands_separate_kick_and_hats(), bassline_and_intro_keep_the_grid(), Biquad (+36 more)

### Community 24 - "rig.rs"
Cohesion: 0.14
Nodes (26): Beam, bracket(), build(), cell_light(), color_wheel(), cube(), cylinder(), gobo() (+18 more)

### Community 25 - "steps"
Cohesion: 0.08
Nodes (24): env, runs-on, steps, timeout-minutes, GH_TOKEN, TAG, tag, jobs (+16 more)

### Community 26 - "host"
Cohesion: 0.29
Nodes (7): env, if, needs, outputs, runs-on, host, val

### Community 27 - "tests.rs"
Cohesion: 0.07
Nodes (53): a_pulsing_dimmer_effect_does_not_pull_the_position_down(), blending_does_not_depend_on_the_order_of_values(), blind_keeps_output_but_monitor_shows_edits(), color_fx_drives_rgb_and_moves(), crossfade_is_a_morph(), cv(), end_scene_follows_jump_to(), fades_between_steps_and_loops() (+45 more)

### Community 28 - "fx_ui.rs"
Cohesion: 0.11
Nodes (35): Id, canvas_swatches(), color_swatches(), swatches(), swatches_row(), color_fx_ui(), edit_colors(), label_row() (+27 more)

### Community 29 - "Note"
Cohesion: 0.05
Nodes (41): Note, .ALL, AmberFolded, AnglesClamped, AnglesKept, BrightnessToDimmer, CellsDropped, CellsRepeated (+33 more)

### Community 30 - "ofl/src/lib.rs"
Cohesion: 0.11
Nodes (16): OflError, Invalid, Json, Skip, best_match_finds_easy_view_names(), embedded_library_has_ofl_and_qlc(), embedded_library_loads(), EMBEDDED_OFL (+8 more)

### Community 31 - "missing_audio.rs"
Cohesion: 0.18
Nodes (12): AUDIO_EXT, CHECK_EVERY, file_name(), finds_missing_and_relinks_keeping_cut(), folder_search_matches_file_names(), index_folder(), missing_id(), MissingAudio (+4 more)

### Community 32 - "views/touch.rs"
Cohesion: 0.08
Nodes (24): COLORS, Drag, Move, Resize, GAP, GRID_STEPS, item_title(), kind_name() (+16 more)

### Community 33 - "dmxcraft"
Cohesion: 0.80
Nodes (5): dmxcraft, dmxcraft-core, dmxcraft-mcp, dmxcraft-ofl, dmxcraft-output

### Community 34 - "core/src/lib.rs"
Cohesion: 0.06
Nodes (19): ChannelDef, ChannelRange, open_value_takes_the_highest_open_range(), Physics, RangeEffect, Closed, Color, Gobo (+11 more)

### Community 36 - "ProfileBuilder"
Cohesion: 0.08
Nodes (26): list_header(), ListAction, Add, Duplicate, Remove, ModeOp, Add, Down (+18 more)

### Community 37 - "Color32"
Cohesion: 0.12
Nodes (26): BAND_HIGH, BAND_LOW, BAND_MID, BLOCK_MUSIC, BLOCK_OBS, BLOCK_VIDEO, border(), c() (+18 more)

### Community 38 - "DMXCraft – UI guidelines"
Cohesion: 0.20
Nodes (9): 1. Principles, 2. Design tokens (`ui/theme.rs`), 3. Layout, 4. Components (`ui/widgets/`), 5. Interaction, 6. Text & icons, 7. UI architecture, 8. Checks before every commit (+1 more)

### Community 39 - "system_fonts.rs"
Cohesion: 0.13
Nodes (3): Emoji, install(), SystemFonts

### Community 40 - "FixtureAction"
Cohesion: 0.07
Nodes (32): FixtureAction, AddToGroup, Copy, CopyLayout, Cut, Delete, Duplicate, InvertOrder (+24 more)

### Community 41 - "scene_grid.rs"
Cohesion: 0.07
Nodes (54): CARD_H, COMPACT_H, programmer_values(), Action, Bank, Compact, CreateSuper, Delete (+46 more)

### Community 42 - "replace.rs"
Cohesion: 0.10
Nodes (22): channels_key(), apply_replace(), apply_to_engine(), axis_range(), ChannelRow, effect_lights(), for_controls(), for_triggers() (+14 more)

### Community 43 - ".end_frame"
Cohesion: 0.08
Nodes (49): alt_click(), bank_step_wraps(), button(), button_rect(), channel_mapping_sets_live_value(), channel_name(), describe(), describe_mapping() (+41 more)

### Community 44 - "ChannelRef"
Cohesion: 0.13
Nodes (4): lerp(), PlayingScene, count_controls(), ChannelRef

### Community 45 - "render.rs"
Cohesion: 0.05
Nodes (39): cone(), cube(), cylinder(), Mesh, meshes_are_valid(), plane(), truss(), tube() (+31 more)

### Community 46 - "DMXCraft – notes for AI assistants"
Cohesion: 0.40
Nodes (4): DMXCraft – notes for AI assistants, Orientation (save tokens), Rules, Structure

### Community 47 - "DmxCraftApp"
Cohesion: 0.13
Nodes (7): block_input(), DmxCraftApp, fill_types(), moved_out(), programmer_rail(), viewport_input(), RecoveryInfo

### Community 48 - "settings_window.rs"
Cohesion: 0.09
Nodes (38): t(), MidiDevice, cable_belongs_to_one_universe(), default_instance_name(), hidden_tabs_from_old_setting(), last_tab_stays(), RECENT_MAX, Settings (+30 more)

### Community 49 - "replace/tests.rs"
Cohesion: 0.20
Nodes (33): a_type_the_show_already_uses_is_not_overwritten(), cells_map_one_to_one(), cmy(), cmy_flags_and_mixed_colors(), color_wheel_to_rgb_and_back(), details_list_every_channel(), drgb(), effect_scenes_open_the_new_dimmer() (+25 more)

### Community 50 - "toolbar.rs"
Cohesion: 0.21
Nodes (8): chip(), divider(), FLY_SECS, H, level(), point_chip(), point_width(), VizView

### Community 51 - "remote/mod.rs"
Cohesion: 0.06
Nodes (35): addresses(), APP_JS, CLIENT_TIMEOUT, Cmd, Color, Press, Track, TrackToggle (+27 more)

### Community 52 - "TouchLayout"
Cohesion: 0.16
Nodes (8): images_are_pruned_and_old_integer_positions_load(), items_find_free_spots(), json_roundtrip_and_cleanup(), LONG_PRESS_MS, pages_can_be_reordered(), TouchImage, TouchLayout, TouchPage

### Community 53 - "send_frame"
Cohesion: 0.10
Nodes (16): Box<dyn serialport::SerialPort>, BREAK, DMX_BAUD, DmxLine, frame_is_break_mark_startcode_and_512_channels(), frame_over_pseudo_terminal(), FRAME_TIME, FTDI_VENDOR_ID (+8 more)

### Community 54 - "time_field.rs"
Cohesion: 0.24
Nodes (6): click_opens_a_number_for_typing(), dragging_still_counts_and_opens_nothing(), escape_leaves_the_value_alone(), paint_unit(), Rig, tab_applies_and_opens_the_next_number()

### Community 55 - "sync/mod.rs"
Cohesion: 0.09
Nodes (23): FeedbackConfig, artnet_timecode_arrives_over_udp(), Config, DEFAULT_OSC_PORT, find_scene(), LINK_PEER_TIMEOUT, listen(), Listener (+15 more)

### Community 57 - "src/heads.rs"
Cohesion: 0.10
Nodes (28): a_layout_without_heads_turns_recognition_off(), bar(), blocks_are_found_between_master_channels(), channels_of_the_fixture_are_set_on_their_head(), detect_heads(), distribute_blocks(), FixtureType, grid_axes() (+20 more)

### Community 58 - "props.rs"
Cohesion: 0.09
Nodes (26): DialogKind, ImportEv2, ImportModel, LoadTexture, LoadVenue, SaveVenue, renumber(), apply_texture() (+18 more)

### Community 59 - "network.rs"
Cohesion: 0.11
Nodes (23): artnet_arrives_at_the_destination(), ARTNET_BROADCAST, artnet_destination(), ARTNET_LEN, artnet_packet(), artnet_packet_layout(), ARTNET_PORT, channels() (+15 more)

### Community 60 - "OrbitCamera"
Cohesion: 0.10
Nodes (12): apply_camera(), camera_json(), camera_views_and_values(), find_point(), quality(), quality_key(), VizView, OrbitCamera (+4 more)

### Community 61 - "stage.rs"
Cohesion: 0.12
Nodes (25): copy_look(), fx_button(), group_pill(), GroupAction, AddSelection, Delete, New, Rename (+17 more)

### Community 65 - "Timeline"
Cohesion: 0.11
Nodes (21): Scene, SceneKind, Fx, Static, Super, audio_grid_sets_tempo_and_offset(), fade_curve_fast_then_slow(), fades() (+13 more)

### Community 66 - "control/timeline.rs"
Cohesion: 0.07
Nodes (27): audio_marks(), AUDIO_TRACK_H, DEFAULT_CLIP_MS, EDGE, fmt_ms(), HEADER_W, HeaderAction, Delete (+19 more)

### Community 67 - "plan_replace"
Cohesion: 0.16
Nodes (12): context(), Ctx, Layout<'a>, MIX, NAMED, norm(), plan_replace(), rgb_channels() (+4 more)

### Community 68 - "steps"
Cohesion: 0.10
Nodes (19): jobs, msi, runs-on, steps, name, on, push, workflow_dispatch (+11 more)

### Community 69 - "fader.rs"
Cohesion: 0.15
Nodes (8): Fader, FaderEvent, Changed, None, Release, ToggleFx, FaderRange, fader_ranges()

### Community 70 - "stage_canvas.rs"
Cohesion: 0.14
Nodes (18): AMBER, BOX, Camera, fixture_rect(), live_colors(), paint_effects(), paint_fixture(), paint_live_corner() (+10 more)

### Community 71 - "app/src/audio.rs"
Cohesion: 0.13
Nodes (17): analysis(), analyze_file(), cache_file(), DECLICK, duration_ms(), has_sound(), mp3_decoder_can_seek(), open_decoder() (+9 more)

### Community 72 - "FixtureId"
Cohesion: 0.13
Nodes (9): Show, aim_moving_head_respects_limits(), .VIRTUAL_DIMMER, Fixture, PatchError, BadUniverse, OutOfRange, Overlap (+1 more)

### Community 73 - "feature.rs"
Cohesion: 0.11
Nodes (20): apply_levels(), block(), chaser_levels(), ChaserFx, ChaserPreset, .ALL, Fill, Inward (+12 more)

### Community 74 - "timeline/tests.rs"
Cohesion: 0.19
Nodes (15): add_menu_with_obs_lists_scenes_and_sources_in_submenus(), add_menu_without_obs_offers_the_settings_instead_of_empty_lists(), blocks_and_the_play_position_snap_to_markers(), context_menus_add_rename_and_delete_markers(), double_click_renames_marker_and_track_with_the_whole_name_selected(), dragging_moves_a_marker_past_another_and_keeps_which_is_which(), keys_jump_between_markers_and_clicks_select_them(), live_mode_can_jump_but_not_edit() (+7 more)

### Community 75 - "app.rs"
Cohesion: 0.13
Nodes (12): Changes, Installed, Update, ControlViews, edit_preview(), installed_changes(), load_step(), LockDialog (+4 more)

### Community 76 - "motion.rs"
Cohesion: 0.08
Nodes (28): along(), apply(), catmull(), circle_goes_round(), dist(), EaseScope, Cycle, Leg (+20 more)

### Community 77 - "DeviceModel"
Cohesion: 0.13
Nodes (7): APC_MK2_PALETTE, DeviceModel, .ALL, ApcMiniMk2, Generic, matching_output(), palette_lookup()

### Community 78 - "viz/mod.rs"
Cohesion: 0.08
Nodes (38): apply_placement(), AXIS_COLORS, deg_quat(), euler_matches_core_rotation(), floor_plan(), FloorShape, GizmoDrag, Handles (+30 more)

### Community 79 - "theme.rs"
Cohesion: 0.08
Nodes (30): Active, CONTRAST, DAYLIGHT, EMBER, FS_BODY, FS_CAPTION, FS_HEADING, FS_TITLE (+22 more)

### Community 80 - "autosave.rs"
Cohesion: 0.19
Nodes (6): AutoSave, autosave_only_when_due_dirty_and_saved_before(), now_secs(), off(), RECOVERY_EVERY, without_folder_nothing_pending()

### Community 81 - "AppState"
Cohesion: 0.11
Nodes (8): AppState, Focus, Bank, Effect, Scenes, Timeline, PatchForm, TimelineView

### Community 82 - "timecode.rs"
Cohesion: 0.10
Nodes (19): add_frames(), ARTNET_PORT, artnet_timecode(), Chase, chase_starts_follows_and_stops(), CHASE_TOLERANCE_MS, Clock, clock_freewheels_and_holds() (+11 more)

### Community 83 - "scene_import.rs"
Cohesion: 0.10
Nodes (26): bank_row(), body(), Desk, DETAILS_H, dialog_selects_imports_and_is_one_undo_step(), find(), finish(), INDENT (+18 more)

### Community 84 - "Shuffle"
Cohesion: 0.13
Nodes (5): Engine, PlayingScene, Random, Rng, Shuffle

### Community 85 - "call"
Cohesion: 0.22
Nodes (27): add_clips(), add_effect(), add_fixtures(), apply_clip_fields(), apply_scene_fields(), call(), changed_scene(), create_scene() (+19 more)

### Community 86 - "MenuAction"
Cohesion: 0.07
Nodes (27): MenuAction, About, AudioFade, AudioMute, CheckUpdates, DmxLevels, ExportPatchList, ImportScenes (+19 more)

### Community 87 - "ShutterEffect"
Cohesion: 0.09
Nodes (19): ShutterEffect, .ALL, Burst, Closed, Lightning, Open, Pulse, RampDown (+11 more)

### Community 88 - "devices.rs"
Cohesion: 0.08
Nodes (19): ARTNET_KEY, DeviceOutput, Driver, ArtNet, EnttecPro, OpenDmx, Sacn, Udmx (+11 more)

### Community 89 - "profile.rs"
Cohesion: 0.09
Nodes (20): beam_angle_order_gives_the_zoom_direction(), CATEGORIES, DMX_CONNECTORS, entity(), entity_text(), fixture_types_detect_kinds_and_keep_keys(), heads_of_a_mode_reach_the_fixture_type(), import_real_ofl_with_16bit_ranges() (+12 more)

### Community 90 - "text_field"
Cohesion: 0.08
Nodes (21): CANVAS_COLORS, color_picker(), hsv_color(), HUE_H, parse_hex(), PRESET_COLORS, SV_H, Swatch (+13 more)

### Community 92 - "app.js"
Cohesion: 0.07
Nodes (68): alpha(), api(), applyTheme(), askPin(), buildTabs(), clamp(), colorOf(), contentRect() (+60 more)

### Community 93 - "runtime.rs"
Cohesion: 0.13
Nodes (12): engine_keeps_running_without_device(), Failing, output_keeps_running_after_a_panic_elsewhere(), OutputStatus, Connecting, Error, Running, Stopped (+4 more)

### Community 94 - "ChannelKind"
Cohesion: 0.06
Nodes (28): FxTarget, toggle_feature(), ChannelKind, .ALL, Amber, Blue, ColorWheel, Control (+20 more)

### Community 95 - "textures.rs"
Cohesion: 0.13
Nodes (26): asphalt(), brick(), builtin(), builtins_are_seamless_and_decode(), carpet(), checker(), cobblestone(), concrete() (+18 more)

### Community 96 - "CapabilityKind"
Cohesion: 0.06
Nodes (30): CapabilityKind, .ALL, ColorIntensity, ColorPreset, ColorTemperature, Effect, EffectSpeed, Focus (+22 more)

### Community 97 - "pdf.rs"
Cohesion: 0.12
Nodes (7): A4, deflate(), Font, font_name(), MISSING, SYSTEM_INFO, write_font()

### Community 98 - "udmx.rs"
Cohesion: 0.13
Nodes (16): CMD_SET_CHANNEL_RANGE, devices(), find(), FRAME, is_udmx(), key_of(), KEY_PREFIX, list() (+8 more)

### Community 99 - "MapPreset"
Cohesion: 0.07
Nodes (31): default_palette(), every_preset_gives_colors(), glyph(), local_inside_and_outside(), MappingFx, MapPreset, .ALL, Bounce (+23 more)

### Community 100 - "audio_triggers.rs"
Cohesion: 0.14
Nodes (11): compute(), env_key(), EnvState, Failed, Loading, Ready, fire(), is_fader() (+3 more)

### Community 101 - "qxf.rs"
Cohesion: 0.22
Nodes (11): channel_def(), child(), convert_qxf(), converts_modes_and_kinds(), kind_from_group(), kind_from_preset(), qlc_physical(), qlc_ranges() (+3 more)

### Community 102 - "profile_builder/heads.rs"
Cohesion: 0.18
Nodes (11): add_head(), current(), distributed(), fit(), grid(), MAX_SIDE, super::ProfileBuilder, split() (+3 more)

### Community 103 - "layout.rs"
Cohesion: 0.14
Nodes (20): ACCENT, both_variants_render_as_pdf_with_several_pages(), builtin_font(), bundled_fonts_have_the_needed_characters(), fit_widths(), INK, MUTED, NOTO_SEMIBOLD (+12 more)

### Community 104 - "pal"
Cohesion: 0.18
Nodes (14): accent(), accent_dim(), accent_hover(), apply(), bg(), fixture_bar(), heading_font(), heading_text() (+6 more)

### Community 105 - "paint_item"
Cohesion: 0.19
Nodes (18): display_label(), item_target(), mapping_of(), content_rect(), fader_parts(), H_VALUE_W, label_galley(), led_color() (+10 more)

### Community 106 - "Transform"
Cohesion: 0.25
Nodes (7): Transform, .ALL, Center, HorizontalSymmetry, None, Reverse, VerticalSymmetry

### Community 107 - "session"
Cohesion: 0.15
Nodes (11): Link, run(), session(), Shared, Status, Connected, Connecting, Failed (+3 more)

### Community 108 - "Placement"
Cohesion: 0.20
Nodes (15): core_direction_matches_visualizer(), hanging_moving_head_directions(), angles(), Calibration, CalPoint, finds_position_and_rotation_from_four_marks(), fit(), Head (+7 more)

### Community 109 - "GroupMember"
Cohesion: 0.22
Nodes (4): GroupMember, members_length(), SceneGroup, Show

### Community 110 - "show.rs"
Cohesion: 0.08
Nodes (14): duplicate_zone_copies_scenes_behind_original(), free_scenes_get_a_bank(), move_scenes_between_banks(), move_zone_reorders_banks(), old_show_files_without_new_fields_load(), SceneSettings, Show, ShowError (+6 more)

### Community 111 - "Changelog"
Cohesion: 0.13
Nodes (14): Added, Added, Added, Added, Changed, Changelog, Fixed, Fixed (+6 more)

### Community 112 - "duration"
Cohesion: 0.18
Nodes (8): Fullscreen, MAX_WAIT, Moving, SETTLE, STABLE_FRAMES, Step, Enter, Maximize

### Community 113 - "snap.rs"
Cohesion: 0.17
Nodes (10): Aabb, angle(), angle_label(), ANGLES, edges_meet_and_grid_otherwise(), FIXTURE_HALF, grid_label(), GRIDS (+2 more)

### Community 114 - "Designed"
Cohesion: 0.17
Nodes (14): Designed, .FOOT, .HEADING_H, .MARGIN, .ROW_H, .TEXT, .TITLES_H, .TOP (+6 more)

### Community 115 - "patch_export.rs"
Cohesion: 0.16
Nodes (14): empty_show_and_missing_type(), export(), file_name(), fixture_type(), format_address(), PatchSheet, Pending, prepare() (+6 more)

### Community 116 - "file_dialog.rs"
Cohesion: 0.19
Nodes (6): Pending, Purpose, ImportScenes, OpenShow, SaveShowAs, SHOW_EXT

### Community 117 - "Object"
Cohesion: 0.14
Nodes (15): axes(), Face, FaceDrag, faces(), hit(), MIN_LEN, paint(), SIZE (+7 more)

### Community 118 - "TouchKind"
Cohesion: 0.15
Nodes (9): add_tile(), TouchKind, Button, Color, Fader, Knob, Label, Tracking (+1 more)

### Community 119 - "crash.rs"
Cohesion: 0.18
Nodes (11): arm(), Armed, civil(), emergency_save(), install(), log_file(), marker_file(), MAX_LOG (+3 more)

### Community 120 - "osc.rs"
Cohesion: 0.18
Nodes (17): decoded(), names_that_cannot_be_addresses_are_skipped(), cmd(), decode(), decode_into(), decodes_messages_and_bundles(), message(), OscArg (+9 more)

### Community 121 - "convert.rs"
Cohesion: 0.14
Nodes (26): angle_range(), capabilities(), channel_kind(), convert_fixture(), default_value(), degrees(), fine_aliases(), Lookup (+18 more)

### Community 122 - "feedback.rs"
Cohesion: 0.14
Nodes (19): diff(), FeedbackStatus, BadTarget, Error, NoTarget, Off, Sending, flag() (+11 more)

### Community 123 - "gltf_import.rs"
Cohesion: 0.17
Nodes (8): linear_to_srgb(), load(), loads_base_color_texture(), loads_embedded_triangle_with_node_transform(), MAX_TRIANGLES, percent_decode(), RawPart, smooth_normals()

### Community 125 - "OutputKind"
Cohesion: 0.29
Nodes (4): OutputKind, .ALL, Devices, Simulation

### Community 126 - "Profile"
Cohesion: 0.10
Nodes (10): AppProfiles, BuilderRequest, Edit, New, Open, Template, import(), fine_names() (+2 more)

### Community 127 - "plan"
Cohesion: 0.29
Nodes (7): plan, publishing, tag, tag-flag, env, outputs, runs-on

### Community 128 - "OutlineTab"
Cohesion: 0.67
Nodes (3): OutlineTab, Fixtures, Objects

### Community 129 - "Command"
Cohesion: 0.14
Nodes (15): Command, Bank, BankStep, Blackout, Master, Refresh, SceneFlash, SceneGo (+7 more)

### Community 130 - "global.rs"
Cohesion: 0.23
Nodes (15): apply(), button(), fader(), hidden_tracking_follow_works(), Input, Press, Value, MAX_HEIGHT (+7 more)

### Community 131 - "dialog.rs"
Cohesion: 0.07
Nodes (15): Button, Dialog, DialogResult, FOOTER_H, FooterButton, HEADER_H, Kind, Cancel (+7 more)

### Community 132 - "CurveShape"
Cohesion: 0.14
Nodes (13): CurveShape, .ALL, Custom, InverseRamp, Pulse, Ramp, Random, Sine (+5 more)

### Community 133 - "updater.rs"
Cohesion: 0.17
Nodes (11): APP_NAME, client(), github_latest(), is_newer(), latest_release(), MSI_ASSET, notes_cover_every_version_above_the_installed_one(), notes_since() (+3 more)

### Community 134 - "qlc-bundle.rs"
Cohesion: 0.22
Nodes (8): git(), main(), run(), dedupe_keys(), git(), main(), qxf_files(), run()

### Community 135 - "EffectKind"
Cohesion: 0.15
Nodes (11): EffectKind, .ALL, ChaserFx, ColorFx, ColorMappings, CurveFx, Mappings, MoveFx (+3 more)

### Community 137 - "i18n/mod.rs"
Cohesion: 0.12
Nodes (10): all_texts_translated(), DE, fill(), Lang, .ALL, De, En, tr! (+2 more)

### Community 138 - "mcp/src/venue.rs"
Cohesion: 0.43
Nodes (11): add_object(), add_truss_and_hang_fixture(), apply_object(), delete_objects(), get_venue(), num(), object_json(), place_fixtures() (+3 more)

### Community 139 - "media.rs"
Cohesion: 0.10
Nodes (25): add_block_menu(), AddBlock, Audio, Obs, ObsSettings, Video, default_media_track(), free_media_track() (+17 more)

### Community 140 - "Theme"
Cohesion: 0.05
Nodes (35): Theme, .ALL, Contrast, Daylight, Ember, Midnight, Night, Paper (+27 more)

### Community 141 - "control/tracking.rs"
Cohesion: 0.13
Nodes (10): bar_row(), color(), edit(), LABEL_W, LIST_W, MAX_HEIGHT, RoomMap, TrackingView (+2 more)

### Community 142 - "enttec_pro.rs"
Cohesion: 0.09
Nodes (14): ICON_PNG, texture(), window_icon(), END, FRAME, KEY_PREFIX, LABEL_SEND_DMX, message() (+6 more)

### Community 143 - "show.rs"
Cohesion: 0.16
Nodes (16): address_map_marks_ranges(), Group, groups_follow_fixture_removal(), json_roundtrip(), LEGACY_UNIVERSES, id_type!, MAX_UNIVERSES, next_free_address_skips_used() (+8 more)

### Community 144 - "window.rs"
Cohesion: 0.11
Nodes (24): color(), Mapper, channel_label(), combo(), hint(), LIST_H, MAP_EXT, MapFile (+16 more)

### Community 145 - "Clip"
Cohesion: 0.15
Nodes (12): select_all(), paint_bands(), paint_beats(), paint_clip(), paint_segments(), paint_triggers(), track_header(), Clip (+4 more)

### Community 146 - "Host"
Cohesion: 0.29
Nodes (11): Host, call_tool(), error(), handle(), handle_one(), host(), initialize(), initialize_and_list() (+3 more)

### Community 147 - "FontId"
Cohesion: 0.17
Nodes (3): Doc<'a>, FontId, caption()

### Community 148 - "Function"
Cohesion: 0.12
Nodes (14): Function, .ALL, Cells, Color, Focus, Fog, Gobo, Intensity (+6 more)

### Community 149 - "time_field.rs"
Cohesion: 0.18
Nodes (12): COMPACT_W, FINE_STEP_MS, format(), MAX_MS, PX_PER_STEP, split(), STEPS_MS, time_field() (+4 more)

### Community 150 - "Tab"
Cohesion: 0.17
Nodes (12): Tab, Ai, .ALL, Audio, Customize, General, Midi, Obs (+4 more)

### Community 151 - "Mode"
Cohesion: 0.18
Nodes (8): Mode, Builder, Control, Setup, Sound, .TABS, Touch, Visualizer

### Community 152 - "AudioPlayer"
Cohesion: 0.18
Nodes (4): AudioPlayer, fader_pickup_after_reset(), has_audio(), mute_and_fade()

### Community 153 - "text_dim"
Cohesion: 0.50
Nodes (3): rgb(), text_dim(), zone_color()

### Community 154 - "UpdateState"
Cohesion: 0.16
Nodes (11): run_updater(), Updater, UpdateState, Available, Checking, Error, Idle, Installed (+3 more)

### Community 155 - "app/src/profiles.rs"
Cohesion: 0.26
Nodes (9): delete(), file(), load_all(), load_user(), save(), sort(), sort_user(), today() (+1 more)

### Community 156 - "builtin_fixture_types"
Cohesion: 0.14
Nodes (13): cv(), demo_is_valid(), demo_show(), empty_show(), ensure_builtin_types(), defaults_are_rendered(), dimmer_effects_dim_rgb_only_fixtures_lit_by_another_scene(), limits_cap_dimmer_and_position() (+5 more)

### Community 157 - "advanced.rs"
Cohesion: 0.19
Nodes (13): advanced(), banks_of(), pick_tile(), Picker, picker_window(), PickTarget, Jump, Protect (+5 more)

### Community 158 - "audio_trigger_ui.rs"
Cohesion: 0.13
Nodes (15): from_pct(), HANDLE, pct(), value_field(), VALUE_H, apply_trigger_pick(), trigger_cx(), trigger_ui() (+7 more)

### Community 160 - "DeckState"
Cohesion: 0.25
Nodes (7): DeckState, Empty, Ended, Fading, Paused, Playing, Ready

### Community 161 - "outline.rs"
Cohesion: 0.06
Nodes (34): Quality, .ALL, High, Low, Medium, Ultra, drag_row(), DragFixtures (+26 more)

### Community 162 - "changelog.rs"
Cohesion: 0.23
Nodes (13): EMBEDDED, Group, group_title(), parse(), plain(), SAMPLE, Section, sections_are_drawn() (+5 more)

### Community 163 - "drag.rs"
Cohesion: 0.39
Nodes (3): drag_number(), endless_delta(), raw_available()

### Community 164 - "ev2.rs"
Cohesion: 0.15
Nodes (15): Missing, argb(), DEFAULT_TRUSS_LEN, Ev2Fixture, Ev2Import, import(), imports_geometry_and_fixtures(), node() (+7 more)

### Community 165 - "Problem"
Cohesion: 0.15
Nodes (19): problem_text(), Problem, DuplicateChannel, DuplicateInMode, DuplicateMode, EmptyChannelName, EmptyMode, EmptyModeName (+11 more)

### Community 166 - "server.rs"
Cohesion: 0.21
Nodes (7): bridge_forwards_to_server(), header(), http_roundtrip(), McpServer, origin_ok(), post(), serve()

### Community 167 - "mcp.rs"
Cohesion: 0.13
Nodes (13): bridge_command(), installed_bridge(), McpLink, McpStatus, Error, Off, Running, VizJob (+5 more)

### Community 168 - "patch_grid.rs"
Cohesion: 0.21
Nodes (12): CELL_H_MAX, CELL_H_MIN, clip(), COLUMNS, Drag, GridMode, Output, Patch (+4 more)

### Community 169 - ".effects_tab"
Cohesion: 0.17
Nodes (8): effect_header(), effect_tiles(), FxFile, FxPreview, import_fx(), remove_effect(), steps_table(), single_block()

### Community 170 - "Snapshot"
Cohesion: 0.29
Nodes (6): following_is_no_undo_step(), History, LIMIT, live_values_are_undoable(), Snapshot, undo_redo_roundtrip()

### Community 171 - "markers.rs"
Cohesion: 0.20
Nodes (9): INPUT_H, FLAG_W, MARKER_H, marker_label(), marker_lane_h(), marker_times(), MarkerUi, PASSED_MS (+1 more)

### Community 172 - "src/tracking.rs"
Cohesion: 0.28
Nodes (4): all_cells(), DEFAULT_HEIGHT, half(), white()

### Community 173 - "midi.rs"
Cohesion: 0.12
Nodes (10): MidiEvent, MidiHub, parse(), parses_note_and_cc(), Input, Midi, MidiMessage, Cc (+2 more)

### Community 174 - "README.md"
Cohesion: 0.25
Nodes (7): Build from source, DMX interfaces, Documentation, Features, Install, License, Screenshots

### Community 176 - "tools.rs"
Cohesion: 0.09
Nodes (39): Prepare, any_obj(), base64(), boolean(), camera_schema(), clip_schema(), failed_add_effect_leaves_scene_unchanged(), failed_super_scene_leaves_nothing() (+31 more)

### Community 177 - "stage_editor.rs"
Cohesion: 0.12
Nodes (15): CanvasMode, Edit, Select, fit(), fixture_pos(), StageCanvas, apply(), Arrange (+7 more)

### Community 179 - "ClipAction"
Cohesion: 0.11
Nodes (17): ClipAction, ApplyGrid, Copy, Cut, Delete, Duplicate, EditScene, Grid (+9 more)

### Community 180 - "plain"
Cohesion: 0.38
Nodes (8): cells(), Column, columns(), plain(), Style, Table, PatchRow, Doc

### Community 181 - "engine.rs"
Cohesion: 0.15
Nodes (13): FadeState, In, Out, MAX_STEP_ADVANCES_PER_TICK, PAN_DEG_PER_S, RELEASE_DARK_MS, RELEASE_LIGHT_MS, SETTLE_MS (+5 more)

### Community 182 - "ClipContent"
Cohesion: 0.14
Nodes (11): ClipContent, Audio, Group, Obs, Scene, Video, is_light(), Track (+3 more)

### Community 183 - "scene_props.rs"
Cohesion: 0.13
Nodes (23): apply_to_others(), BAR_H, bar_slider(), block_props(), child(), chip(), fit_mapping(), FX_EXT (+15 more)

### Community 185 - "Grip"
Cohesion: 0.40
Nodes (5): Grip, Body, Corner, EdgeX, EdgeY

### Community 186 - "Keyboard and MIDI mapping"
Cohesion: 0.29
Nodes (6): Keyboard and MIDI mapping, Making new elements mappable, Mappable elements, Setting up MIDI controllers (Settings → MIDI), Turning mapping on, Window

### Community 187 - "AI assistant (MCP)"
Cohesion: 0.29
Nodes (6): AI assistant (MCP), Connecting, Security, Structure, Tools, Turning it on

### Community 188 - "3D visualizer"
Cohesion: 0.29
Nodes (6): 3D visualizer, Camera points, Import from Easy View 2, Next steps, Technology, Venue

### Community 189 - "ColorPreset"
Cohesion: 0.17
Nodes (10): ColorPreset, .ALL, Burst, KnightRider, Perlin, Plasma, Rainbow, RandomFill (+2 more)

### Community 190 - "app/src/sound.rs"
Cohesion: 0.24
Nodes (4): Player, start_player(), DeckRt, PadRt

### Community 191 - "PlanShape"
Cohesion: 0.20
Nodes (8): PlanShape, .ALL, BarHorizontal, BarVertical, Effect, Matrix, Round, Square

### Community 192 - "lock.rs"
Cohesion: 0.31
Nodes (7): digest(), hash_and_verify(), hash_password(), hex(), MASTER, unlocks(), verify()

### Community 193 - "FadeCurve"
Cohesion: 0.20
Nodes (6): FadeCurve, .ALL, FastSlow, Linear, SlowFast, Smooth

### Community 194 - "SOUND tab"
Cohesion: 0.33
Nodes (5): Crossfade, Keys and MIDI, Pads, Players, SOUND tab

### Community 195 - "super"
Cohesion: 0.21
Nodes (10): alive(), GROUP, HEADER, KEY_TIMELINE, LinkMessage, Alive, ByeBye, parse() (+2 more)

### Community 196 - "env"
Cohesion: 0.40
Nodes (5): ANNOUNCEMENT_BODY, ANNOUNCEMENT_TITLE, PRERELEASE_FLAG, RELEASE_COMMIT, env

### Community 197 - "OSC, tempo and timecode"
Cohesion: 0.29
Nodes (6): Example: Rekordbox with TimecodeLink, OSC input, OSC output (feedback), OSC, tempo and timecode, Tempo, Timecode

### Community 200 - "menu.rs"
Cohesion: 0.08
Nodes (12): begin(), context(), dropdown(), ICON_SLOT, item(), ITEM_H, MenuItem, MenuItem<'a> (+4 more)

### Community 201 - "Capability"
Cohesion: 0.18
Nodes (7): add_range_until_every_value_is_used(), cap_for_kind(), Capability, normalize_repairs_gaps(), ProfileChannel, ranges(), ranges_always_cover_0_to_255()

### Community 203 - "Touch surface"
Cohesion: 0.40
Nodes (4): Adding elements, Editing, Operating, Touch surface

### Community 204 - "Drag"
Cohesion: 0.29
Nodes (7): Drag, FadeIn, FadeOut, Lead, Left, Move, Right

### Community 205 - "DmxFrame"
Cohesion: 0.11
Nodes (4): addresses_are_one_based(), DmxFrame, UNIVERSE_SIZE, Engine

### Community 206 - "build-local-artifacts"
Cohesion: 0.22
Nodes (9): container, if, name, needs, runs-on, strategy, build-local-artifacts, fail-fast (+1 more)

### Community 207 - "collect_values"
Cohesion: 0.27
Nodes (8): build_steps(), channel_kind(), collect_values(), existing_fixtures(), fixture_json(), parse_color_opt(), parse_hex(), resolve_channel()

### Community 208 - "bridge.rs"
Cohesion: 0.36
Nodes (5): dechunk(), error_for(), forward(), not_running_gives_error_with_id(), run()

### Community 209 - "palettes.rs"
Cohesion: 0.57
Nodes (6): builtin(), load_user(), named(), NamedPalette, path(), save_user()

### Community 210 - "Value"
Cohesion: 0.31
Nodes (7): media_action(), media_settings(), names(), open(), read_json(), seek(), send_json()

### Community 211 - "label_tokens"
Cohesion: 0.38
Nodes (6): icons_only(), label_with_glyphs(), label_tokens(), LabelPart, Icon, Text

### Community 212 - "apply"
Cohesion: 0.31
Nodes (10): apply(), find_item(), state_json(), tracking_moves_and_switches_a_target(), channels_of(), current_color(), current_position(), item_value() (+2 more)

### Community 213 - "Category"
Cohesion: 0.22
Nodes (9): Category, All, Beam, Color, Dimmer, Gobo, .ITEMS, Other (+1 more)

### Community 214 - "ScenePropsView"
Cohesion: 0.28
Nodes (5): ScenePropsView, Tab, Effects, Properties, Third

### Community 215 - "Easing"
Cohesion: 0.22
Nodes (8): Easing, .ALL, Custom, EaseIn, EaseInOut, EaseOut, EaseOutIn, Linear

### Community 216 - "fixture_settings.rs"
Cohesion: 0.39
Nodes (4): body(), caption(), hanging_of(), range_row()

### Community 217 - "super"
Cohesion: 0.32
Nodes (4): on_switches(), roundtrip(), switch_value(), SWITCHES

### Community 218 - "TriggerBand"
Cohesion: 0.25
Nodes (5): TriggerBand, .ALL, High, Low, Mid

### Community 219 - "Info"
Cohesion: 0.38
Nodes (6): Info, Tempo, TempoSource, Link, Osc, ClockState

### Community 220 - "UpdateBadge"
Cohesion: 0.29
Nodes (7): UpdateBadge, Available, Busy, Error, Installed, InstallerStarted, None

### Community 221 - "InstallKind"
Cohesion: 0.33
Nodes (7): install_kind(), installed_by_msi(), InstallKind, Browser, Msi, Updater, Release

### Community 222 - "BankScope"
Cohesion: 0.29
Nodes (6): BankScope, All, Bank, Banks, Off, OutsideBank

### Community 223 - "ObsAction"
Cohesion: 0.40
Nodes (5): fire(), obs_label(), ObsAction, Scene, Source

### Community 224 - "MatchRule"
Cohesion: 0.50
Nodes (4): MatchRule, Address, Name, NameRemapped

### Community 225 - "LoopMode"
Cohesion: 0.67
Nodes (3): LoopMode, Loop, Once

### Community 230 - "views/sound.rs"
Cohesion: 0.17
Nodes (19): AUDIO_EXT, audio_files(), BAR_H, clock(), crossfade_bar(), deck_color(), DECK_H, deck_name() (+11 more)

### Community 231 - "look.rs"
Cohesion: 0.26
Nodes (14): color_wheel_gets_nearest_slot(), is_color(), Look, LookTarget, Channel, VirtualDimmer, position_in_degrees(), rgbw_to_rgb_and_back() (+6 more)

### Community 232 - "announce"
Cohesion: 0.25
Nodes (9): env, if, needs, runs-on, env, env, BUILD_MANIFEST_NAME, GH_TOKEN (+1 more)

### Community 234 - "plan.rs"
Cohesion: 0.27
Nodes (7): clamp(), default_position(), grid(), grid_fits_inside(), MARGIN, row(), row_is_evenly_spread()

### Community 236 - "release.ps1"
Cohesion: 0.60
Nodes (3): Fail(), Run(), Undo()

### Community 240 - "pointer"
Cohesion: 0.67
Nodes (3): hovering(), os_cursor(), pointer()

### Community 241 - "video_out.rs"
Cohesion: 0.12
Nodes (18): CHUNK, DEFAULT_PORT, get(), header(), host_ok(), lock(), media_id(), mime() (+10 more)

### Community 257 - "with"
Cohesion: 0.29
Nodes (7): with, merge-multiple, name, path, pattern, persist-credentials, submodules

### Community 272 - "measure.rs"
Cohesion: 0.25
Nodes (4): End, Measure, snap_points(), SNAP_PX

### Community 276 - "mcp/src/profiles.rs"
Cohesion: 0.17
Nodes (11): DEFAULT_PORT, MemoryProfiles, ProfileStore, create_list_update_delete(), delete(), format(), get(), list() (+3 more)

### Community 340 - "Layer"
Cohesion: 0.15
Nodes (8): Layer, Live, Programmer, Quick, quick_action(), Center, Off, On

### Community 348 - "ViewCtx"
Cohesion: 0.09
Nodes (17): section_header(), View, ViewCtx, FixtureSettings, SetupView, StageEditorView, ZonesView, add_page() (+9 more)

## Knowledge Gaps
- **707 isolated node(s):** `Update`, `Loading`, `Loading`, `Failed`, `OpenShow` (+702 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1774 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **23 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `t()` connect `settings_window.rs` to `library_panel.rs`, `dialog.rs`, `core/src/venue.rs`, `programmer.rs`, `Calibrate`, `i18n/mod.rs`, `profile_builder.rs`, `media.rs`, `Theme`, `control/tracking.rs`, `replace_dialog.rs`, `viz/library.rs`, `window.rs`, `Clip`, `measure.rs`, `titlebar.rs`, `app/src/profiles.rs`, `fx_ui.rs`, `advanced.rs`, `audio_trigger_ui.rs`, `missing_audio.rs`, `views/touch.rs`, `outline.rs`, `changelog.rs`, `ProfileBuilder`, `FixtureAction`, `scene_grid.rs`, `.effects_tab`, `.end_frame`, `patch_grid.rs`, `DmxCraftApp`, `stage_editor.rs`, `toolbar.rs`, `plain`, `scene_props.rs`, `props.rs`, `stage.rs`, `control/timeline.rs`, `fader.rs`, `app.rs`, `viz/mod.rs`, `palettes.rs`, `AppState`, `scene_import.rs`, `ScenePropsView`, `fixture_settings.rs`, `text_field`, `ViewCtx`, `textures.rs`, `profile_builder/heads.rs`, `layout.rs`, `views/sound.rs`, `paint_item`, `snap.rs`, `Designed`, `patch_export.rs`, `file_dialog.rs`, `TouchKind`?**
  _High betweenness centrality (0.112) - this node is a cross-community bridge._
- **Are the 229 inferred relationships involving `t()` (e.g. with `.apply_menu()` and `.autosave_tick()`) actually correct?**
  _`t()` has 229 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Update`, `Loading`, `Loading` to the rest of the system?**
  _707 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `SoundPlayer` be split into smaller, more focused modules?**
  _Cohesion score 0.12380952380952381 - nodes in this community are weakly interconnected._
- **Why does `Show` connect `show.rs` to `SoundPlayer`, `library_panel.rs`, `import.rs`, `core/src/venue.rs`, `programmer.rs`, `fx.rs`, `app/src/obs.rs`, `media.rs`, `replace_dialog.rs`, `control/tracking.rs`, `ChannelRef`, `show.rs`, `window.rs`, `measure.rs`, `Control`, `rig.rs`, `text_dim`, `tests.rs`, `builtin_fixture_types`, `ofl/src/lib.rs`, `missing_audio.rs`, `views/touch.rs`, `core/src/lib.rs`, `FixtureAction`, `scene_grid.rs`, `Snapshot`, `.end_frame`, `.effects_tab`, `patch_grid.rs`, `ChannelRef`, `DmxCraftApp`, `replace.rs`, `stage_editor.rs`, `replace/tests.rs`, `remote/mod.rs`, `TouchLayout`, `engine.rs`, `tools.rs`, `sync/mod.rs`, `scene_props.rs`, `src/heads.rs`, `OrbitCamera`, `Timeline`, `plan_replace`, `stage_canvas.rs`, `FixtureId`, `feature.rs`, `timeline/tests.rs`, `app.rs`, `motion.rs`, `viz/mod.rs`, `theme.rs`, `autosave.rs`, `AppState`, `timecode.rs`, `scene_import.rs`, `apply`, `collect_values`, `call`, `fixture_settings.rs`, `ViewCtx`, `runtime.rs`, `src/tracking.rs`, `layout.rs`, `paint_item`, `session`, `Placement`, `GroupMember`, `snap.rs`, `patch_export.rs`, `Object`?**
  _High betweenness centrality (0.098) - this node is a cross-community bridge._
- **Should `library_panel.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.13636363636363635 - nodes in this community are weakly interconnected._
- **Why does `Engine` connect `ChannelRef` to `library_panel.rs`, `global.rs`, `programmer.rs`, `Calibrate`, `app/src/obs.rs`, `profile_builder.rs`, `media.rs`, `replace_dialog.rs`, `control/tracking.rs`, `Theme`, `show.rs`, `window.rs`, `Clip`, `Host`, `mcp/src/venue.rs`, `mcp/src/profiles.rs`, `AudioPlayer`, `rig.rs`, `tests.rs`, `builtin_fixture_types`, `advanced.rs`, `audio_trigger_ui.rs`, `views/touch.rs`, `core/src/lib.rs`, `ProfileBuilder`, `mcp.rs`, `FixtureAction`, `scene_grid.rs`, `Snapshot`, `.end_frame`, `ChannelRef`, `replace.rs`, `DmxCraftApp`, `settings_window.rs`, `stage_editor.rs`, `tools.rs`, `remote/mod.rs`, `engine.rs`, `sync/mod.rs`, `Obs`, `scene_props.rs`, `src/heads.rs`, `stage.rs`, `control/timeline.rs`, `.feedback`, `app/src/audio.rs`, `timeline/tests.rs`, `app.rs`, `DmxFrame`, `AppState`, `timecode.rs`, `scene_import.rs`, `apply`, `Layer`, `Shuffle`, `call`, `text_field`, `ViewCtx`, `runtime.rs`, `ChannelKind`, `audio_triggers.rs`, `paint_item`, `show.rs`, `crash.rs`, `feedback.rs`?**
  _High betweenness centrality (0.093) - this node is a cross-community bridge._