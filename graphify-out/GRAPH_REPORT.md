# Graph Report - DmxCraft  (2026-12-09)

## Corpus Check
- 201 files · ~418,113 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 22 file(s) not represented in the graph (top: (none) 5, .ttf 4, .ico 2)

## Summary
- 5698 nodes · 14589 edges · 229 communities (205 shown, 24 thin omitted)
- Extraction: 96% EXTRACTED · 4% INFERRED · 0% AMBIGUOUS · INFERRED: 609 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `dabb486f`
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
- Theme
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
- ButtonStyle
- dmxcraft
- core/src/lib.rs
- t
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
- dialog.rs
- remote/mod.rs
- TouchLayout
- send_frame
- time_field.rs
- sync/mod.rs
- src/heads.rs
- ViewCtx
- network.rs
- assist.rs
- stage.rs
- Knob<'a>
- .show_items
- Timeline
- control/timeline.rs
- plan_replace
- steps
- fader.rs
- .show
- app/src/audio.rs
- FixtureId
- feature.rs
- timeline/tests.rs
- Changes
- motion.rs
- DeviceModel
- viz/mod.rs
- theme.rs
- autosave.rs
- AppState
- timecode.rs
- scene_import.rs
- Shuffle
- .ui
- Sync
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
- FixtureLimits
- layout.rs
- pal
- paint_item
- Transform
- .marker_lane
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
- Quality
- osc.rs
- convert.rs
- feedback.rs
- gltf_import.rs
- object_box
- output/src/lib.rs
- Profile
- plan
- VizView
- Command
- global.rs
- icon_library.rs
- CurveShape
- settings.rs
- qlc-bundle.rs
- EffectKind
- Calibrate
- i18n/mod.rs
- mcp/src/venue.rs
- media.rs
- Stroke
- control/tracking.rs
- enttec_pro.rs
- show.rs
- window.rs
- Clip
- Host
- fixture_menu.rs
- Function
- .show
- Tab
- Mode
- AudioPlayer
- resolve
- updater.rs
- app/src/profiles.rs
- core/src/lib.rs
- OrbitCamera
- audio_trigger_ui.rs
- FxHasher
- DeckState
- .row
- Driver
- drag.rs
- ev2.rs
- Problem
- server.rs
- mcp.rs
- patch_grid.rs
- MenuItem<'a>
- Snapshot
- markers.rs
- src/tracking.rs
- midi.rs
- README.md
- tools.rs
- stage_editor.rs
- ClipAction
- plain
- SlotKind
- jump_setup
- scene_props.rs
- Layer
- Grip
- Keyboard and MIDI mapping
- AI assistant (MCP)
- 3D visualizer
- builtin_fixture_types
- venue_object_schema
- stage_canvas.rs
- arc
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
- palettes.rs
- label_tokens
- apply
- Cmd
- Show
- Swatch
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
- views/touch.rs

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

## Communities (229 total, 24 thin omitted)

### Community 1 - "library_panel.rs"
Cohesion: 0.10
Nodes (23): LibraryDrag, BuilderRequest, Edit, New, Open, Template, template(), builtin_types() (+15 more)

### Community 2 - "DmxOutput"
Cohesion: 0.12
Nodes (7): NullOutput, RecordingOutput, DmxOutput, OutputError, NotFound, Transfer, Failing

### Community 3 - "import.rs"
Cohesion: 0.10
Nodes (41): Item, address_wins_over_name_and_every_fixture_is_used_once(), by_name(), cv(), empty(), FixtureLink, FixtureMatch, FixtureMatchEntry (+33 more)

### Community 4 - "core/src/venue.rs"
Cohesion: 0.07
Nodes (19): aim_at_points_beam_to_target(), aiming_a_moving_head_inverts_its_direction(), Environment, fixture_folders_are_exclusive(), FixtureFolder, hang_below_nearest_truss(), IDENTITY, Material (+11 more)

### Community 5 - "programmer.rs"
Cohesion: 0.09
Nodes (43): ProgrammerMode, Blind, Edit, Live, FADER_W, Category, All, Beam (+35 more)

### Community 6 - "SoundBoard"
Cohesion: 0.13
Nodes (11): Deck, DECKS, default_board_is_not_saved_and_old_shows_load(), file_name(), MIN_WIDTH, Pad, pad_grid_keeps_used_pads(), PAD_GRID_MAX (+3 more)

### Community 7 - "steps"
Cohesion: 0.09
Nodes (22): env, CARGO_TERM_COLOR, jobs, test, os, name, on, pull_request (+14 more)

### Community 8 - "fx.rs"
Cohesion: 0.10
Nodes (42): all_presets_render_every_beam(), apply(), apply_effect(), apply_effect_hold(), Beam, beams(), burst_width_widens_rings(), color_span() (+34 more)

### Community 9 - "app/src/obs.rs"
Cohesion: 0.06
Nodes (44): digest(), hash_and_verify(), hash_password(), hex(), MASTER, unlocks(), verify(), auth_matches_obs_websocket_example() (+36 more)

### Community 10 - "Theme"
Cohesion: 0.05
Nodes (35): Theme, .ALL, Contrast, Daylight, Ember, Midnight, Night, Paper (+27 more)

### Community 11 - "ChannelRef"
Cohesion: 0.07
Nodes (4): edit_preview(), load_step(), Engine, SceneProgress

### Community 12 - "replace_dialog.rs"
Cohesion: 0.10
Nodes (17): dialog_keeps_its_size_and_replaces(), dim(), error_text(), function_row(), FUNCTION_W, locked_closes_the_dialog(), MAX_MOVES, Open (+9 more)

### Community 13 - "viz/library.rs"
Cohesion: 0.13
Nodes (16): BLACK, Builder, builtin(), builtins_insert_with_fresh_ids(), DARK, EXT, GREY, load_user() (+8 more)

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
Cohesion: 0.09
Nodes (10): GridMode, Beat, Time, is_light(), Marker, Timeline, Track, TrackKind (+2 more)

### Community 19 - "titlebar.rs"
Cohesion: 0.05
Nodes (64): audio_control(), AudioInfo, clip(), delete(), HEIGHT, k(), levels(), lock() (+56 more)

### Community 20 - "Control"
Cohesion: 0.06
Nodes (34): channel_name(), describe(), describe_mapping(), t_deleted(), add_find_and_json(), ButtonMode, Toggle, Value (+26 more)

### Community 21 - "Serialize"
Cohesion: 0.08
Nodes (13): bx(), find_box(), mp4_duration_ms(), reads_mp4_length(), VideoOutput, Browser, Media, B64 (+5 more)

### Community 22 - "Icon"
Cohesion: 0.02
Nodes (85): Icon, AlignH, AlignV, ArrangeGrid, ArrangeRow, ArrowsH, Builder, Camera (+77 more)

### Community 23 - "core/src/audio.rs"
Cohesion: 0.06
Nodes (45): audio_segment(), analyze(), Analyzer, AudioAnalysis, AudioGrid, AudioSegment, bands_separate_kick_and_hats(), bassline_and_intro_keep_the_grid() (+37 more)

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
Cohesion: 0.08
Nodes (46): a_pulsing_dimmer_effect_does_not_pull_the_position_down(), blending_does_not_depend_on_the_order_of_values(), blind_keeps_output_but_monitor_shows_edits(), color_fx_drives_rgb_and_moves(), crossfade_is_a_morph(), cv(), end_scene_follows_jump_to(), fades_between_steps_and_loops() (+38 more)

### Community 28 - "fx_ui.rs"
Cohesion: 0.11
Nodes (30): Id, color_fx_ui(), edit_colors(), label_row(), LABEL_W, paint_strip(), palette_editor(), PaletteStore (+22 more)

### Community 29 - "Note"
Cohesion: 0.05
Nodes (41): Note, .ALL, AmberFolded, AnglesClamped, AnglesKept, BrightnessToDimmer, CellsDropped, CellsRepeated (+33 more)

### Community 30 - "ofl/src/lib.rs"
Cohesion: 0.13
Nodes (13): OflError, Invalid, Json, Skip, best_match_finds_easy_view_names(), embedded_library_has_ofl_and_qlc(), embedded_library_loads(), EMBEDDED_OFL (+5 more)

### Community 31 - "missing_audio.rs"
Cohesion: 0.21
Nodes (12): AUDIO_EXT, CHECK_EVERY, file_name(), finds_missing_and_relinks_keeping_cut(), folder_search_matches_file_names(), index_folder(), missing_id(), MissingAudio (+4 more)

### Community 32 - "ButtonStyle"
Cohesion: 0.29
Nodes (7): ButtonStyle, .ALL, Led, Normal, Outline, Round, Switch

### Community 33 - "dmxcraft"
Cohesion: 0.80
Nodes (5): dmxcraft, dmxcraft-core, dmxcraft-mcp, dmxcraft-ofl, dmxcraft-output

### Community 34 - "core/src/lib.rs"
Cohesion: 0.11
Nodes (16): ChannelDef, ChannelRange, open_value_takes_the_highest_open_range(), RangeEffect, Closed, Color, Gobo, Open (+8 more)

### Community 36 - "t"
Cohesion: 0.04
Nodes (64): kind_color(), capability_fields(), card_row(), category_label(), check(), color_label(), FileJob, Export (+56 more)

### Community 37 - "Color32"
Cohesion: 0.13
Nodes (26): BAND_HIGH, BAND_LOW, BAND_MID, BLOCK_MUSIC, BLOCK_OBS, BLOCK_VIDEO, border(), c() (+18 more)

### Community 38 - "DMXCraft – UI guidelines"
Cohesion: 0.20
Nodes (9): 1. Principles, 2. Design tokens (`ui/theme.rs`), 3. Layout, 4. Components (`ui/widgets/`), 5. Interaction, 6. Text & icons, 7. UI architecture, 8. Checks before every commit (+1 more)

### Community 39 - "system_fonts.rs"
Cohesion: 0.13
Nodes (3): Emoji, install(), SystemFonts

### Community 40 - "FixtureAction"
Cohesion: 0.09
Nodes (27): FixtureAction, AddToGroup, Copy, CopyLayout, Cut, Delete, Duplicate, InvertOrder (+19 more)

### Community 41 - "scene_grid.rs"
Cohesion: 0.07
Nodes (52): programmer_values(), Action, Bank, Compact, CreateSuper, Delete, DuplicateScene, Flash (+44 more)

### Community 42 - "replace.rs"
Cohesion: 0.12
Nodes (26): channels_key(), apply_replace(), apply_to_engine(), ChannelRow, count_controls(), Ctx, effect_lights(), for_controls() (+18 more)

### Community 43 - ".end_frame"
Cohesion: 0.09
Nodes (45): alt_click(), bank_step_wraps(), button(), button_rect(), channel_mapping_sets_live_value(), fader(), fader_channels(), fire() (+37 more)

### Community 44 - "ChannelRef"
Cohesion: 0.08
Nodes (16): FadeState, In, Out, lerp(), MAX_STEP_ADVANCES_PER_TICK, PAN_DEG_PER_S, PlayingScene, RELEASE_DARK_MS (+8 more)

### Community 45 - "render.rs"
Cohesion: 0.05
Nodes (39): cone(), cube(), cylinder(), Mesh, meshes_are_valid(), plane(), truss(), tube() (+31 more)

### Community 46 - "DMXCraft – notes for AI assistants"
Cohesion: 0.40
Nodes (4): DMXCraft – notes for AI assistants, Orientation (save tokens), Rules, Structure

### Community 47 - "DmxCraftApp"
Cohesion: 0.14
Nodes (4): DmxCraftApp, fill_types(), installed_changes(), LockDialog

### Community 48 - "settings_window.rs"
Cohesion: 0.11
Nodes (38): block_input(), moved_out(), OUTPUT_HZ, programmer_rail(), RAIL_W, REPO_URL, viewport_input(), t() (+30 more)

### Community 49 - "replace/tests.rs"
Cohesion: 0.18
Nodes (34): a_type_the_show_already_uses_is_not_overwritten(), cells_map_one_to_one(), cmy(), cmy_flags_and_mixed_colors(), color_wheel_to_rgb_and_back(), details_list_every_channel(), drgb(), effect_scenes_open_the_new_dimmer() (+26 more)

### Community 50 - "dialog.rs"
Cohesion: 0.09
Nodes (15): DialogResult, FOOTER_H, FooterButton, HEADER_H, INPUT_H, LABEL_W, select_all(), chip() (+7 more)

### Community 51 - "remote/mod.rs"
Cohesion: 0.07
Nodes (28): addresses(), APP_JS, CLIENT_TIMEOUT, DEFAULT_PORT, FONT_ICONS, FONT_TEXT, header(), hex() (+20 more)

### Community 52 - "TouchLayout"
Cohesion: 0.16
Nodes (8): images_are_pruned_and_old_integer_positions_load(), items_find_free_spots(), json_roundtrip_and_cleanup(), LONG_PRESS_MS, pages_can_be_reordered(), TouchImage, TouchLayout, TouchPage

### Community 53 - "send_frame"
Cohesion: 0.10
Nodes (16): Box<dyn serialport::SerialPort>, BREAK, DMX_BAUD, DmxLine, frame_is_break_mark_startcode_and_512_channels(), frame_over_pseudo_terminal(), FRAME_TIME, FTDI_VENDOR_ID (+8 more)

### Community 54 - "time_field.rs"
Cohesion: 0.12
Nodes (17): click_opens_a_number_for_typing(), COMPACT_W, dragging_still_counts_and_opens_nothing(), escape_leaves_the_value_alone(), FINE_STEP_MS, format(), MAX_MS, paint_unit() (+9 more)

### Community 55 - "sync/mod.rs"
Cohesion: 0.11
Nodes (20): FeedbackConfig, Config, DEFAULT_OSC_PORT, find_scene(), Info, LINK_PEER_TIMEOUT, Listener, lock() (+12 more)

### Community 57 - "src/heads.rs"
Cohesion: 0.08
Nodes (31): a_layout_without_heads_turns_recognition_off(), bar(), blocks_are_found_between_master_channels(), ch(), channels_of_the_fixture_are_set_on_their_head(), detect_heads(), distribute_blocks(), FixtureType (+23 more)

### Community 58 - "ViewCtx"
Cohesion: 0.09
Nodes (24): fold_section(), ViewCtx, VizView, apply_placement(), renumber(), drop_marker(), Folder, VizView (+16 more)

### Community 59 - "network.rs"
Cohesion: 0.13
Nodes (22): artnet_arrives_at_the_destination(), ARTNET_BROADCAST, artnet_destination(), ARTNET_LEN, artnet_packet(), artnet_packet_layout(), ARTNET_PORT, channels() (+14 more)

### Community 60 - "assist.rs"
Cohesion: 0.20
Nodes (10): apply_camera(), camera_json(), camera_views_and_values(), find_point(), quality(), quality_key(), VizView, decode_texture() (+2 more)

### Community 61 - "stage.rs"
Cohesion: 0.11
Nodes (25): copy_look(), fx_button(), group_pill(), GroupAction, AddSelection, Delete, New, Rename (+17 more)

### Community 65 - "Timeline"
Cohesion: 0.11
Nodes (19): audio_grid_sets_tempo_and_offset(), ClipContent, Audio, Group, Obs, Scene, Video, fade_curve_fast_then_slow() (+11 more)

### Community 66 - "control/timeline.rs"
Cohesion: 0.09
Nodes (21): audio_marks(), AUDIO_TRACK_H, DEFAULT_CLIP_MS, EDGE, HEADER_W, HeaderAction, Delete, Duplicate (+13 more)

### Community 67 - "plan_replace"
Cohesion: 0.18
Nodes (10): context(), Layout<'a>, MIX, NAMED, norm(), plan_replace(), rgb_channels(), SAME (+2 more)

### Community 68 - "steps"
Cohesion: 0.10
Nodes (19): jobs, msi, runs-on, steps, name, on, push, workflow_dispatch (+11 more)

### Community 69 - "fader.rs"
Cohesion: 0.10
Nodes (16): DOT_H, Fader, FaderEvent, Changed, None, Release, ToggleFx, FaderRange (+8 more)

### Community 70 - ".show"
Cohesion: 0.28
Nodes (5): Camera, fixture_rect(), live_colors(), StageInteraction, strobe_hz()

### Community 71 - "app/src/audio.rs"
Cohesion: 0.11
Nodes (19): analysis(), analyze_file(), cache_file(), DECLICK, duration_ms(), has_sound(), mp3_decoder_can_seek(), open_decoder() (+11 more)

### Community 72 - "FixtureId"
Cohesion: 0.13
Nodes (10): aim_moving_head_respects_limits(), .VIRTUAL_DIMMER, Fixture, Group, PatchError, BadUniverse, OutOfRange, Overlap (+2 more)

### Community 73 - "feature.rs"
Cohesion: 0.10
Nodes (22): FxPreview, apply_levels(), block(), chaser_levels(), ChaserFx, ChaserPreset, .ALL, Fill (+14 more)

### Community 74 - "timeline/tests.rs"
Cohesion: 0.17
Nodes (16): Catalog, add_menu_with_obs_lists_scenes_and_sources_in_submenus(), add_menu_without_obs_offers_the_settings_instead_of_empty_lists(), blocks_and_the_play_position_snap_to_markers(), context_menus_add_rename_and_delete_markers(), double_click_renames_marker_and_track_with_the_whole_name_selected(), dragging_moves_a_marker_past_another_and_keeps_which_is_which(), keys_jump_between_markers_and_clicks_select_them() (+8 more)

### Community 75 - "Changes"
Cohesion: 0.67
Nodes (3): Changes, Installed, Update

### Community 76 - "motion.rs"
Cohesion: 0.06
Nodes (36): along(), apply(), catmull(), circle_goes_round(), dist(), EaseScope, Cycle, Leg (+28 more)

### Community 77 - "DeviceModel"
Cohesion: 0.11
Nodes (10): default_feedback(), channel_label(), APC_MK2_PALETTE, DeviceModel, .ALL, ApcMiniMk2, Generic, matching_output() (+2 more)

### Community 78 - "viz/mod.rs"
Cohesion: 0.14
Nodes (23): AXIS_COLORS, deg_quat(), euler_matches_core_rotation(), GizmoDrag, hit_y(), model_tex_id(), move_all(), Pick (+15 more)

### Community 79 - "theme.rs"
Cohesion: 0.10
Nodes (24): CONTRAST, DAYLIGHT, EMBER, FS_BODY, FS_CAPTION, FS_HEADING, FS_TITLE, HEADING_FAMILY (+16 more)

### Community 80 - "autosave.rs"
Cohesion: 0.18
Nodes (7): AutoSave, autosave_only_when_due_dirty_and_saved_before(), now_secs(), off(), RECOVERY_EVERY, RecoveryInfo, without_folder_nothing_pending()

### Community 81 - "AppState"
Cohesion: 0.15
Nodes (7): AppState, Focus, Bank, Effect, Scenes, Timeline, PatchForm

### Community 82 - "timecode.rs"
Cohesion: 0.10
Nodes (19): add_frames(), ARTNET_PORT, artnet_timecode(), Chase, chase_starts_follows_and_stops(), CHASE_TOLERANCE_MS, Clock, clock_freewheels_and_holds() (+11 more)

### Community 83 - "scene_import.rs"
Cohesion: 0.14
Nodes (21): bank_row(), body(), DETAILS_H, INDENT, labels(), list(), MARK, Off (+13 more)

### Community 84 - "Shuffle"
Cohesion: 0.13
Nodes (5): Engine, PlayingScene, Random, Rng, Shuffle

### Community 85 - ".ui"
Cohesion: 0.16
Nodes (6): fmt_ms(), LaneGrab, Level, Point, Segment, TimelineView

### Community 86 - "Sync"
Cohesion: 0.17
Nodes (9): artnet_timecode_arrives_over_udp(), listen(), ListenStatus, Error, Listening, Off, osc_arrives_over_udp(), shared_socket() (+1 more)

### Community 87 - "ShutterEffect"
Cohesion: 0.15
Nodes (12): ShutterEffect, .ALL, Burst, Closed, Lightning, Open, Pulse, RampDown (+4 more)

### Community 88 - "devices.rs"
Cohesion: 0.12
Nodes (12): ARTNET_KEY, DeviceOutput, health_with(), list_devices(), missing_devices_are_reported_not_fatal(), network_outputs_are_always_listed(), NetworkConfig, open_without_assignment_fails_clearly() (+4 more)

### Community 89 - "profile.rs"
Cohesion: 0.08
Nodes (20): beam_angle_order_gives_the_zoom_direction(), CATEGORIES, DMX_CONNECTORS, entity(), entity_text(), fine_names(), fixture_types_detect_kinds_and_keep_keys(), heads_of_a_mode_reach_the_fixture_type() (+12 more)

### Community 90 - "text_field"
Cohesion: 0.16
Nodes (8): text_field(), time_field_compact(), chip(), CHIP_H, editor(), GROUP_COLOR, GroupDrag, strip()

### Community 92 - "app.js"
Cohesion: 0.07
Nodes (68): alpha(), api(), applyTheme(), askPin(), buildTabs(), clamp(), colorOf(), contentRect() (+60 more)

### Community 93 - "runtime.rs"
Cohesion: 0.15
Nodes (11): engine_keeps_running_without_device(), output_keeps_running_after_a_panic_elsewhere(), OutputStatus, Connecting, Error, Running, Stopped, RECONNECT_DELAY (+3 more)

### Community 94 - "ChannelKind"
Cohesion: 0.06
Nodes (26): ChannelKind, .ALL, Amber, Blue, ColorWheel, Control, Dimmer, Fan (+18 more)

### Community 95 - "textures.rs"
Cohesion: 0.12
Nodes (28): asphalt(), brick(), builtin(), builtins_are_seamless_and_decode(), carpet(), checker(), cobblestone(), concrete() (+20 more)

### Community 96 - "CapabilityKind"
Cohesion: 0.06
Nodes (32): cap_for_kind(), Capability, CapabilityKind, .ALL, ColorIntensity, ColorPreset, ColorTemperature, Effect (+24 more)

### Community 97 - "pdf.rs"
Cohesion: 0.08
Nodes (10): A4, deflate(), Doc<'a>, Font, font_name(), FontId, MISSING, SYSTEM_INFO (+2 more)

### Community 98 - "udmx.rs"
Cohesion: 0.12
Nodes (18): DmxDevice, list(), CMD_SET_CHANNEL_RANGE, devices(), find(), FRAME, is_udmx(), key_of() (+10 more)

### Community 99 - "MapPreset"
Cohesion: 0.07
Nodes (31): default_palette(), every_preset_gives_colors(), glyph(), local_inside_and_outside(), MappingFx, MapPreset, .ALL, Bounce (+23 more)

### Community 100 - "audio_triggers.rs"
Cohesion: 0.09
Nodes (17): compute(), env_key(), EnvState, Failed, Loading, Ready, fire(), is_fader() (+9 more)

### Community 101 - "qxf.rs"
Cohesion: 0.14
Nodes (12): Physics, channel_def(), child(), convert_qxf(), converts_modes_and_kinds(), kind_from_group(), kind_from_preset(), qlc_physical() (+4 more)

### Community 103 - "layout.rs"
Cohesion: 0.13
Nodes (22): ACCENT, both_variants_render_as_pdf_with_several_pages(), builtin_font(), bundled_fonts_have_the_needed_characters(), Column, columns(), fit_widths(), INK (+14 more)

### Community 104 - "pal"
Cohesion: 0.18
Nodes (14): accent(), accent_dim(), accent_hover(), apply(), bg(), fixture_bar(), heading_font(), heading_text() (+6 more)

### Community 105 - "paint_item"
Cohesion: 0.25
Nodes (14): mapping_of(), content_rect(), fader_parts(), H_VALUE_W, icons_only(), label_galley(), led_color(), paint_cover() (+6 more)

### Community 106 - "Transform"
Cohesion: 0.25
Nodes (7): Transform, .ALL, Center, HorizontalSymmetry, None, Reverse, VerticalSymmetry

### Community 108 - "Placement"
Cohesion: 0.24
Nodes (14): core_direction_matches_visualizer(), hanging_moving_head_directions(), angles(), Calibration, CalPoint, finds_position_and_rotation_from_four_marks(), fit(), Head (+6 more)

### Community 109 - "GroupMember"
Cohesion: 0.22
Nodes (4): GroupMember, members_length(), SceneGroup, Show

### Community 110 - "show.rs"
Cohesion: 0.08
Nodes (16): BankScope, All, Bank, Banks, Off, OutsideBank, duplicate_zone_copies_scenes_behind_original(), free_scenes_get_a_bank() (+8 more)

### Community 111 - "Changelog"
Cohesion: 0.13
Nodes (14): Added, Added, Added, Added, Changed, Changelog, Fixed, Fixed (+6 more)

### Community 112 - "duration"
Cohesion: 0.16
Nodes (8): Fullscreen, MAX_WAIT, Moving, SETTLE, STABLE_FRAMES, Step, Enter, Maximize

### Community 113 - "snap.rs"
Cohesion: 0.17
Nodes (10): Aabb, angle(), angle_label(), ANGLES, edges_meet_and_grid_otherwise(), FIXTURE_HALF, grid_label(), GRIDS (+2 more)

### Community 114 - "Designed"
Cohesion: 0.21
Nodes (9): Designed, .FOOT, .HEADING_H, .MARGIN, .ROW_H, .TEXT, .TITLES_H, .TOP (+1 more)

### Community 115 - "patch_export.rs"
Cohesion: 0.17
Nodes (13): empty_show_and_missing_type(), export(), file_name(), fixture_type(), format_address(), Pending, prepare(), render() (+5 more)

### Community 116 - "file_dialog.rs"
Cohesion: 0.19
Nodes (6): Pending, Purpose, ImportScenes, OpenShow, SaveShowAs, SHOW_EXT

### Community 117 - "Object"
Cohesion: 0.23
Nodes (8): axes(), Face, FaceDrag, faces(), hit(), MIN_LEN, paint(), SIZE

### Community 118 - "TouchKind"
Cohesion: 0.18
Nodes (8): TouchKind, Button, Color, Fader, Knob, Label, Tracking, Xy

### Community 119 - "Quality"
Cohesion: 0.25
Nodes (6): Quality, .ALL, High, Low, Medium, Ultra

### Community 120 - "osc.rs"
Cohesion: 0.20
Nodes (16): cmd(), decode(), decode_into(), decodes_messages_and_bundles(), encode(), message(), OscArg, Bool (+8 more)

### Community 121 - "convert.rs"
Cohesion: 0.14
Nodes (26): angle_range(), capabilities(), channel_kind(), convert_fixture(), default_value(), degrees(), fine_aliases(), Lookup (+18 more)

### Community 122 - "feedback.rs"
Cohesion: 0.13
Nodes (20): decoded(), diff(), FeedbackStatus, BadTarget, Error, NoTarget, Off, Sending (+12 more)

### Community 123 - "gltf_import.rs"
Cohesion: 0.15
Nodes (9): linear_to_srgb(), load(), loads_base_color_texture(), loads_embedded_triangle_with_node_transform(), MAX_TRIANGLES, percent_decode(), RawPart, smooth_normals() (+1 more)

### Community 124 - "object_box"
Cohesion: 0.22
Nodes (7): floor_plan(), FloorShape, Handles, object_box(), paint_box(), seg_dist(), shape_mesh()

### Community 125 - "output/src/lib.rs"
Cohesion: 0.13
Nodes (5): OutputConfig, OutputKind, .ALL, Devices, Simulation

### Community 126 - "Profile"
Cohesion: 0.16
Nodes (9): AppProfiles, current(), distributed(), fit(), ModeHeads, Profile, ProfileHead, ProfileMode (+1 more)

### Community 127 - "plan"
Cohesion: 0.29
Nodes (7): plan, publishing, tag, tag-flag, env, outputs, runs-on

### Community 128 - "VizView"
Cohesion: 0.08
Nodes (18): DialogKind, ImportEv2, ImportModel, LoadTexture, LoadVenue, SaveVenue, Mode, Build (+10 more)

### Community 129 - "Command"
Cohesion: 0.14
Nodes (15): Command, Bank, BankStep, Blackout, Master, Refresh, SceneFlash, SceneGo (+7 more)

### Community 130 - "global.rs"
Cohesion: 0.23
Nodes (15): apply(), button(), fader(), hidden_tracking_follow_works(), Input, Press, Value, MAX_HEIGHT (+7 more)

### Community 131 - "icon_library.rs"
Cohesion: 0.24
Nodes (4): glyph(), LIBRARY, paint(), ICON_FAMILY

### Community 132 - "CurveShape"
Cohesion: 0.14
Nodes (13): CurveShape, .ALL, Custom, InverseRamp, Pulse, Ramp, Random, Sine (+5 more)

### Community 133 - "settings.rs"
Cohesion: 0.18
Nodes (5): cable_belongs_to_one_universe(), default_instance_name(), hidden_tabs_from_old_setting(), last_tab_stays(), RECENT_MAX

### Community 134 - "qlc-bundle.rs"
Cohesion: 0.24
Nodes (8): git(), main(), run(), dedupe_keys(), git(), main(), qxf_files(), run()

### Community 135 - "EffectKind"
Cohesion: 0.13
Nodes (11): EffectKind, .ALL, ChaserFx, ColorFx, ColorMappings, CurveFx, Mappings, MoveFx (+3 more)

### Community 137 - "i18n/mod.rs"
Cohesion: 0.07
Nodes (21): arm(), Armed, civil(), emergency_save(), install(), log_file(), marker_file(), MAX_LOG (+13 more)

### Community 138 - "mcp/src/venue.rs"
Cohesion: 0.43
Nodes (11): add_object(), add_truss_and_hang_fixture(), apply_object(), delete_objects(), get_venue(), num(), object_json(), place_fixtures() (+3 more)

### Community 139 - "media.rs"
Cohesion: 0.08
Nodes (26): add_block_menu(), AddBlock, Audio, Obs, ObsSettings, Video, default_media_track(), free_media_track() (+18 more)

### Community 140 - "Stroke"
Cohesion: 0.04
Nodes (34): CANVAS_COLORS, canvas_swatches(), color_picker(), hsv_color(), HUE_H, parse_hex(), PRESET_COLORS, SV_H (+26 more)

### Community 141 - "control/tracking.rs"
Cohesion: 0.17
Nodes (9): bar_row(), color(), edit(), LABEL_W, LIST_W, MAX_HEIGHT, RoomMap, TrackingView (+1 more)

### Community 142 - "enttec_pro.rs"
Cohesion: 0.15
Nodes (11): END, FRAME, KEY_PREFIX, LABEL_SEND_DMX, message(), message_layout(), MESSAGE_LEN, RETRY (+3 more)

### Community 143 - "show.rs"
Cohesion: 0.11
Nodes (24): address_map_marks_ranges(), groups_follow_fixture_removal(), json_roundtrip(), LEGACY_UNIVERSES, id_type!, MAX_UNIVERSES, next_free_address_skips_used(), old_show_files_without_new_fields_load() (+16 more)

### Community 144 - "window.rs"
Cohesion: 0.11
Nodes (25): color(), Mapper, Overlay, combo(), hint(), LIST_H, MAP_EXT, MapFile (+17 more)

### Community 145 - "Clip"
Cohesion: 0.12
Nodes (13): paint_bands(), paint_beats(), paint_clip(), paint_segments(), paint_triggers(), track_header(), Clip, FadeCurve (+5 more)

### Community 146 - "Host"
Cohesion: 0.14
Nodes (13): DEFAULT_PORT, Host, MemoryProfiles, call_tool(), error(), handle(), handle_one(), host() (+5 more)

### Community 147 - "fixture_menu.rs"
Cohesion: 0.17
Nodes (8): fit(), fixture_pos(), apply(), MenuPlace, Patch, Stage, StageEditor, SIZES

### Community 148 - "Function"
Cohesion: 0.14
Nodes (13): Function, .ALL, Cells, Color, Focus, Fog, Gobo, Intensity (+5 more)

### Community 149 - ".show"
Cohesion: 0.29
Nodes (5): Desk, dialog_selects_imports_and_is_one_undo_step(), find(), finish(), SceneImport

### Community 150 - "Tab"
Cohesion: 0.15
Nodes (12): Tab, Ai, .ALL, Audio, Customize, General, Midi, Obs (+4 more)

### Community 151 - "Mode"
Cohesion: 0.17
Nodes (8): Mode, Builder, Control, Setup, Sound, .TABS, Touch, Visualizer

### Community 152 - "AudioPlayer"
Cohesion: 0.13
Nodes (8): AudioPlayer, fader_pickup_after_reset(), has_audio(), mute_and_fade(), WaveState, Failed, Loading, Ready

### Community 153 - "resolve"
Cohesion: 0.18
Nodes (8): Active, Overrides, overrides_apply(), resolve(), rgb(), set_overrides(), set_theme(), zone_color()

### Community 154 - "updater.rs"
Cohesion: 0.06
Nodes (42): EMBEDDED, Group, group_title(), parse(), plain(), SAMPLE, Section, sections_are_drawn() (+34 more)

### Community 155 - "app/src/profiles.rs"
Cohesion: 0.23
Nodes (10): delete(), file(), load_all(), load_user(), save(), sort(), sort_user(), today() (+2 more)

### Community 156 - "core/src/lib.rs"
Cohesion: 0.07
Nodes (13): cv(), demo_is_valid(), demo_show(), empty_show(), ensure_builtin_types(), addresses_are_one_based(), UNIVERSE_SIZE, ChannelValue (+5 more)

### Community 158 - "audio_trigger_ui.rs"
Cohesion: 0.25
Nodes (9): apply_trigger_pick(), trigger_cx(), trigger_ui(), TriggerAction, CancelPick, None, Pick, TriggerCx (+1 more)

### Community 160 - "DeckState"
Cohesion: 0.25
Nodes (7): DeckState, Empty, Ended, Fading, Paused, Playing, Ready

### Community 161 - ".row"
Cohesion: 0.22
Nodes (14): DragObjects, Tree, TreeAction, Delete, Drop, Duplicate, GroupSelection, NewFolder (+6 more)

### Community 162 - "Driver"
Cohesion: 0.20
Nodes (7): Driver, ArtNet, EnttecPro, OpenDmx, Sacn, Udmx, Vm116

### Community 163 - "drag.rs"
Cohesion: 0.39
Nodes (3): drag_number(), endless_delta(), raw_available()

### Community 164 - "ev2.rs"
Cohesion: 0.21
Nodes (12): Missing, argb(), DEFAULT_TRUSS_LEN, Ev2Fixture, Ev2Import, import(), imports_geometry_and_fixtures(), node() (+4 more)

### Community 165 - "Problem"
Cohesion: 0.14
Nodes (20): problem_text(), Problem, DuplicateChannel, DuplicateInMode, DuplicateMode, EmptyChannelName, EmptyMode, EmptyModeName (+12 more)

### Community 166 - "server.rs"
Cohesion: 0.12
Nodes (12): dechunk(), error_for(), forward(), not_running_gives_error_with_id(), run(), bridge_forwards_to_server(), header(), http_roundtrip() (+4 more)

### Community 167 - "mcp.rs"
Cohesion: 0.13
Nodes (13): bridge_command(), installed_bridge(), McpLink, McpStatus, Error, Off, Running, VizJob (+5 more)

### Community 168 - "patch_grid.rs"
Cohesion: 0.07
Nodes (22): View, body(), caption(), FixtureSettings, hanging_of(), range_row(), SetupView, CELL_H_MAX (+14 more)

### Community 170 - "Snapshot"
Cohesion: 0.29
Nodes (6): following_is_no_undo_step(), History, LIMIT, live_values_are_undoable(), Snapshot, undo_redo_roundtrip()

### Community 171 - "markers.rs"
Cohesion: 0.22
Nodes (8): FLAG_W, MARKER_H, marker_label(), marker_lane_h(), marker_times(), MarkerUi, PASSED_MS, RENAME_W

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
Nodes (71): add_clips(), add_effect(), add_fixtures(), any_obj(), apply_clip_fields(), apply_scene_fields(), base64(), boolean() (+63 more)

### Community 177 - "stage_editor.rs"
Cohesion: 0.15
Nodes (11): CanvasMode, Edit, Select, StageCanvas, Arrange, AlignH, AlignV, Grid (+3 more)

### Community 179 - "ClipAction"
Cohesion: 0.11
Nodes (17): ClipAction, ApplyGrid, Copy, Cut, Delete, Duplicate, EditScene, Grid (+9 more)

### Community 180 - "plain"
Cohesion: 0.28
Nodes (12): cells(), fixtures_text(), plain(), Style, summary(), Table, universe_info(), universe_title() (+4 more)

### Community 181 - "SlotKind"
Cohesion: 0.21
Nodes (7): SlotKind, .ALL, Color, Frost, Gobo, Open, Prism

### Community 182 - "jump_setup"
Cohesion: 0.43
Nodes (6): jump_rounds(), jump_setup(), random_jump_also_at_an_early_end_and_per_scene(), random_jump_starts_one_of_the_selected_scenes(), random_jump_with_two_scenes_alternates_and_one_repeats(), random_jump_without_selection_picks_another_scene_of_the_bank()

### Community 183 - "scene_props.rs"
Cohesion: 0.06
Nodes (51): load_meter(), advanced(), banks_of(), pick_tile(), Picker, picker_window(), PickTarget, Jump (+43 more)

### Community 184 - "Layer"
Cohesion: 0.33
Nodes (4): Layer, .ALL, Blend, Cover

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

### Community 189 - "builtin_fixture_types"
Cohesion: 0.40
Nodes (5): defaults_are_rendered(), dimmer_effects_dim_rgb_only_fixtures_lit_by_another_scene(), limits_cap_dimmer_and_position(), tracking_aims_heads_at_the_point_and_releases_softly(), builtin_fixture_types()

### Community 190 - "venue_object_schema"
Cohesion: 0.67
Nodes (3): props!, obj(), venue_object_schema()

### Community 191 - "stage_canvas.rs"
Cohesion: 0.12
Nodes (19): AMBER, BOX, paint_effects(), paint_fixture(), paint_live_corner(), paint_shape_icon(), UV, WHITE (+11 more)

### Community 193 - "arc"
Cohesion: 0.25
Nodes (3): ICON_PNG, texture(), window_icon()

### Community 194 - "SOUND tab"
Cohesion: 0.33
Nodes (5): Crossfade, Keys and MIDI, Pads, Players, SOUND tab

### Community 195 - "super"
Cohesion: 0.13
Nodes (14): alive(), GROUP, HEADER, KEY_TIMELINE, LinkMessage, Alive, ByeBye, parse() (+6 more)

### Community 196 - "env"
Cohesion: 0.40
Nodes (5): ANNOUNCEMENT_BODY, ANNOUNCEMENT_TITLE, PRERELEASE_FLAG, RELEASE_COMMIT, env

### Community 197 - "OSC, tempo and timecode"
Cohesion: 0.29
Nodes (6): Example: Rekordbox with TimecodeLink, OSC input, OSC output (feedback), OSC, tempo and timecode, Tempo, Timecode

### Community 200 - "menu.rs"
Cohesion: 0.13
Nodes (10): begin(), context(), ICON_SLOT, item(), ITEM_H, MenuItem, MIN_W, separator() (+2 more)

### Community 201 - "Capability"
Cohesion: 0.36
Nodes (5): add_range_until_every_value_is_used(), normalize_repairs_gaps(), ProfileChannel, ranges(), ranges_always_cover_0_to_255()

### Community 202 - "Dialog<'a>"
Cohesion: 0.12
Nodes (7): Button, Dialog, Dialog<'a>, Kind, Cancel, Primary, Secondary

### Community 203 - "Touch surface"
Cohesion: 0.40
Nodes (4): Adding elements, Editing, Operating, Touch surface

### Community 204 - "Drag"
Cohesion: 0.29
Nodes (7): Drag, FadeIn, FadeOut, Lead, Left, Move, Right

### Community 206 - "build-local-artifacts"
Cohesion: 0.22
Nodes (9): container, if, name, needs, runs-on, strategy, build-local-artifacts, fail-fast (+1 more)

### Community 209 - "palettes.rs"
Cohesion: 0.57
Nodes (6): builtin(), load_user(), named(), NamedPalette, path(), save_user()

### Community 211 - "label_tokens"
Cohesion: 0.47
Nodes (5): label_with_glyphs(), label_tokens(), LabelPart, Icon, Text

### Community 212 - "apply"
Cohesion: 0.35
Nodes (10): apply(), find_item(), state_json(), tracking_moves_and_switches_a_target(), channels_of(), current_color(), current_position(), item_value() (+2 more)

### Community 214 - "Cmd"
Cohesion: 0.29
Nodes (7): Cmd, Color, Press, Track, TrackToggle, Value, Xy

### Community 225 - "Swatch"
Cohesion: 0.50
Nodes (4): Swatch, Auto, Color, Custom

### Community 230 - "views/sound.rs"
Cohesion: 0.17
Nodes (20): color_swatches(), AUDIO_EXT, audio_files(), BAR_H, clock(), crossfade_bar(), deck_color(), DECK_H (+12 more)

### Community 231 - "look.rs"
Cohesion: 0.24
Nodes (15): color_wheel_gets_nearest_slot(), is_color(), Look, LookTarget, Channel, VirtualDimmer, position_in_degrees(), rgbw_to_rgb_and_back() (+7 more)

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
Cohesion: 0.26
Nodes (5): End, Measure, snap_points(), SNAP_PX, project()

### Community 276 - "mcp/src/profiles.rs"
Cohesion: 0.29
Nodes (9): ProfileStore, create_list_update_delete(), delete(), format(), get(), list(), save(), summary() (+1 more)

### Community 340 - "Layer"
Cohesion: 0.14
Nodes (8): Layer, Live, Programmer, Quick, quick_action(), Center, Off, On

### Community 348 - "views/touch.rs"
Cohesion: 0.07
Nodes (34): ControlViews, section_header(), add_page(), add_tile(), COLORS, display_label(), Drag, Move (+26 more)

## Knowledge Gaps
- **707 isolated node(s):** `Update`, `Loading`, `Loading`, `Failed`, `OpenShow` (+702 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1773 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **24 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `t()` connect `settings_window.rs` to `library_panel.rs`, `settings.rs`, `programmer.rs`, `Calibrate`, `i18n/mod.rs`, `Theme`, `media.rs`, `Stroke`, `control/tracking.rs`, `replace_dialog.rs`, `viz/library.rs`, `window.rs`, `Clip`, `measure.rs`, `titlebar.rs`, `Control`, `.show`, `fixture_menu.rs`, `updater.rs`, `app/src/profiles.rs`, `fx_ui.rs`, `audio_trigger_ui.rs`, `missing_audio.rs`, `.row`, `t`, `FixtureAction`, `scene_grid.rs`, `patch_grid.rs`, `DmxCraftApp`, `stage_editor.rs`, `dialog.rs`, `plain`, `scene_props.rs`, `ViewCtx`, `stage.rs`, `control/timeline.rs`, `fader.rs`, `viz/mod.rs`, `palettes.rs`, `scene_import.rs`, `.ui`, `text_field`, `views/touch.rs`, `textures.rs`, `views/sound.rs`, `layout.rs`, `.marker_lane`, `snap.rs`, `patch_export.rs`, `file_dialog.rs`, `Quality`?**
  _High betweenness centrality (0.111) - this node is a cross-community bridge._
- **Are the 229 inferred relationships involving `t()` (e.g. with `.apply_menu()` and `.autosave_tick()`) actually correct?**
  _`t()` has 229 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Update`, `Loading`, `Loading` to the rest of the system?**
  _707 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `SoundPlayer` be split into smaller, more focused modules?**
  _Cohesion score 0.12941176470588237 - nodes in this community are weakly interconnected._
- **Why does `Engine` connect `ChannelRef` to `library_panel.rs`, `global.rs`, `programmer.rs`, `Calibrate`, `i18n/mod.rs`, `app/src/obs.rs`, `media.rs`, `replace_dialog.rs`, `control/tracking.rs`, `Theme`, `show.rs`, `window.rs`, `Clip`, `Host`, `fixture_menu.rs`, `mcp/src/profiles.rs`, `.show`, `AudioPlayer`, `rig.rs`, `core/src/lib.rs`, `audio_trigger_ui.rs`, `t`, `mcp.rs`, `patch_grid.rs`, `scene_grid.rs`, `Snapshot`, `.end_frame`, `ChannelRef`, `replace.rs`, `DmxCraftApp`, `settings_window.rs`, `tools.rs`, `remote/mod.rs`, `jump_setup`, `sync/mod.rs`, `scene_props.rs`, `src/heads.rs`, `ViewCtx`, `mcp/src/venue.rs`, `stage.rs`, `control/timeline.rs`, `.feedback`, `app/src/audio.rs`, `FixtureId`, `timeline/tests.rs`, `DmxFrame`, `timecode.rs`, `scene_import.rs`, `apply`, `.ui`, `Sync`, `Layer`, `Shuffle`, `text_field`, `views/touch.rs`, `runtime.rs`, `audio_triggers.rs`, `paint_item`, `.marker_lane`, `feedback.rs`?**
  _High betweenness centrality (0.100) - this node is a cross-community bridge._
- **Should `library_panel.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.09672830725462304 - nodes in this community are weakly interconnected._
- **Why does `Show` connect `FixtureId` to `SoundPlayer`, `library_panel.rs`, `import.rs`, `core/src/venue.rs`, `programmer.rs`, `fx.rs`, `app/src/obs.rs`, `media.rs`, `replace_dialog.rs`, `control/tracking.rs`, `ChannelRef`, `show.rs`, `window.rs`, `measure.rs`, `fixture_menu.rs`, `Control`, `.show`, `rig.rs`, `resolve`, `tests.rs`, `core/src/lib.rs`, `ofl/src/lib.rs`, `missing_audio.rs`, `FixtureAction`, `scene_grid.rs`, `Snapshot`, `.end_frame`, `patch_grid.rs`, `ChannelRef`, `replace.rs`, `DmxCraftApp`, `settings_window.rs`, `stage_editor.rs`, `replace/tests.rs`, `remote/mod.rs`, `TouchLayout`, `src/tracking.rs`, `jump_setup`, `sync/mod.rs`, `scene_props.rs`, `src/heads.rs`, `assist.rs`, `builtin_fixture_types`, `stage_canvas.rs`, `plan_replace`, `.show`, `feature.rs`, `timeline/tests.rs`, `motion.rs`, `DmxFrame`, `viz/mod.rs`, `theme.rs`, `autosave.rs`, `AppState`, `timecode.rs`, `scene_import.rs`, `apply`, `views/touch.rs`, `runtime.rs`, `layout.rs`, `Placement`, `GroupMember`, `show.rs`, `snap.rs`, `patch_export.rs`, `Object`, `tools.rs`, `object_box`?**
  _High betweenness centrality (0.098) - this node is a cross-community bridge._