# Graph Report - DmxCraft  (2026-12-05)

## Corpus Check
- 200 files · ~416,033 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 22 file(s) not represented in the graph (top: (none) 5, .ttf 4, .ico 2)

## Summary
- 5659 nodes · 14473 edges · 238 communities (215 shown, 23 thin omitted)
- Extraction: 96% EXTRACTED · 4% INFERRED · 0% AMBIGUOUS · INFERRED: 596 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `77921393`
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
- .update
- Theme
- ChannelRef
- target_shape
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
- fixture_settings.rs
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
- fx/mapping.rs
- remote/mod.rs
- TouchLayout
- send_frame
- time_field.rs
- sync/mod.rs
- src/heads.rs
- replace_dialog.rs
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
- stage_canvas.rs
- app/src/audio.rs
- FixtureId
- feature.rs
- timeline/tests.rs
- app.rs
- motion.rs
- engine.rs
- viz/mod.rs
- theme.rs
- autosave.rs
- AppState
- timecode.rs
- scene_import.rs
- Shuffle
- .ui
- Obs
- ShutterEffect
- devices.rs
- profile.rs
- core/src/venue.rs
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
- show.rs
- layout.rs
- app/src/obs.rs
- paint_item
- Transform
- bridge.rs
- Placement
- GroupMember
- BankScope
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
- Settings
- gltf_import.rs
- MenuItem<'a>
- output/src/lib.rs
- Sync
- plan
- VizView
- Command
- global.rs
- icon_library.rs
- CurveShape
- ColorPreset
- ofl-bundle.rs
- EffectKind
- Calibrate
- i18n/mod.rs
- mcp/src/venue.rs
- Catalog
- Stroke
- control/tracking.rs
- enttec_pro.rs
- ShowError
- DeviceModel
- Clip
- Host
- Tab
- Function
- .marker_lane
- ClipContent
- changelog.rs
- AudioPlayer
- AudioGrid
- updater.rs
- app/src/profiles.rs
- ChannelValue
- OrbitCamera
- audio_trigger_ui.rs
- FxHasher
- DeckState
- .row
- BankScope
- crash.rs
- ev2.rs
- Problem
- server.rs
- mcp.rs
- .push
- .scene
- Snapshot
- Prepare
- WaveState
- midi.rs
- README.md
- tools.rs
- Arrange
- ClipAction
- src/tracking.rs
- .show
- lock.rs
- scene_props.rs
- Chase
- props.rs
- Keyboard and MIDI mapping
- AI assistant (MCP)
- 3D visualizer
- Effect
- Pick
- Deserialize
- DmxFrame
- arc
- SOUND tab
- super
- env
- OSC, tempo and timecode
- Mapper
- de.rs
- toolbar.rs
- .default
- Dialog<'a>
- Touch surface
- Drag
- Shape
- build-local-artifacts
- Item
- super
- palettes.rs
- .check_placement
- label_tokens
- apply
- IconButton
- make
- Layer
- Show
- FilterKind
- CanvasMode
- Grip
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
- t

## God Nodes (most connected - your core abstractions)
1. `Ui` - 322 edges
2. `Engine` - 296 edges
3. `t()` - 278 edges
4. `Show` - 241 edges
5. `AppState` - 145 edges
6. `Icon` - 122 edges
7. `ViewCtx` - 102 edges
8. `Timeline` - 91 edges
9. `ChannelKind` - 88 edges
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

## Communities (238 total, 23 thin omitted)

### Community 1 - "library_panel.rs"
Cohesion: 0.06
Nodes (25): LibraryDrag, DialogResult, FOOTER_H, FooterButton, HEADER_H, INPUT_H, LABEL_W, text_field() (+17 more)

### Community 2 - "DmxOutput"
Cohesion: 0.12
Nodes (7): NullOutput, RecordingOutput, DmxOutput, OutputError, NotFound, Transfer, Failing

### Community 3 - "import.rs"
Cohesion: 0.23
Nodes (28): address_wins_over_name_and_every_fixture_is_used_once(), by_name(), cv(), empty(), HEAD, hidden_selected_scenes_become_visible_and_loose_scenes_get_a_bank(), identical_patch_keeps_every_value_including_pan_tilt(), ids_do_not_collide_and_existing_content_stays() (+20 more)

### Community 4 - "core/src/venue.rs"
Cohesion: 0.11
Nodes (11): renumber(), duplicate_object(), Environment, fixture_folders_are_exclusive(), FixtureFolder, hang_below_nearest_truss(), Material, Object (+3 more)

### Community 5 - "programmer.rs"
Cohesion: 0.12
Nodes (35): FADER_W, Category, All, Beam, Color, Dimmer, Gobo, .ITEMS (+27 more)

### Community 6 - "SoundBoard"
Cohesion: 0.12
Nodes (12): Deck, DECKS, default_board_is_not_saved_and_old_shows_load(), file_name(), MIN_WIDTH, Pad, pad_grid_keeps_used_pads(), PAD_GRID_MAX (+4 more)

### Community 7 - "steps"
Cohesion: 0.09
Nodes (22): env, CARGO_TERM_COLOR, jobs, test, os, name, on, pull_request (+14 more)

### Community 8 - "fx.rs"
Cohesion: 0.18
Nodes (26): all_presets_render_every_beam(), apply(), Beam, beams(), burst_width_widens_rings(), color_span(), ColorFx, fbm() (+18 more)

### Community 9 - ".update"
Cohesion: 0.15
Nodes (13): fire(), Link, media_action(), media_settings(), names(), open(), read_json(), run() (+5 more)

### Community 10 - "Theme"
Cohesion: 0.06
Nodes (24): Theme, .ALL, Contrast, Daylight, Ember, Midnight, Night, Paper (+16 more)

### Community 12 - "target_shape"
Cohesion: 0.17
Nodes (16): bank_step_wraps(), channel_mapping_sets_live_value(), fire(), fixed_channels_work_without_selection(), group_set(), index_targets(), is_on(), mapping() (+8 more)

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
Nodes (30): SettingsCx, DmxDevice, all_zero_frame_is_compressed(), COMPRESSED_SLOTS, DATA_SLOTS, devices(), encode_frame(), full_frame_uses_data_reports() (+22 more)

### Community 17 - "OBS integration"
Cohesion: 0.25
Nodes (7): Browser source, OBS actions, OBS integration, Setup, Sound of videos, Tips, Video blocks

### Community 18 - "Timeline"
Cohesion: 0.07
Nodes (27): default_media_track(), free_media_track(), TimelineView, has_audio(), FLAG_W, MARKER_H, marker_label(), marker_lane_h() (+19 more)

### Community 19 - "titlebar.rs"
Cohesion: 0.05
Nodes (63): audio_control(), AudioInfo, clip(), delete(), HEIGHT, k(), levels(), load_meter() (+55 more)

### Community 20 - "Control"
Cohesion: 0.06
Nodes (37): default_feedback(), Overlay, MapFile, add_find_and_json(), ButtonMode, Toggle, Value, channels_key() (+29 more)

### Community 21 - "Serialize"
Cohesion: 0.11
Nodes (8): load_file(), B64, b64_decode(), b64_encode(), Blob, ModelPart, part_roundtrip_through_json(), Texture

### Community 22 - "Icon"
Cohesion: 0.02
Nodes (85): Icon, AlignH, AlignV, ArrangeGrid, ArrangeRow, ArrowsH, Builder, Camera (+77 more)

### Community 23 - "core/src/audio.rs"
Cohesion: 0.12
Nodes (30): analyze(), bands_separate_kick_and_hats(), bassline_and_intro_keep_the_grid(), BPM_MAX, BPM_MIN, detect_grid(), detect_segments(), energy_curve() (+22 more)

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
Nodes (57): a_pulsing_dimmer_effect_does_not_pull_the_position_down(), blending_does_not_depend_on_the_order_of_values(), blind_keeps_output_but_monitor_shows_edits(), color_fx_drives_rgb_and_moves(), crossfade_is_a_morph(), cv(), defaults_are_rendered(), dimmer_effects_dim_rgb_only_fixtures_lit_by_another_scene() (+49 more)

### Community 28 - "fx_ui.rs"
Cohesion: 0.11
Nodes (29): Id, color_fx_ui(), edit_colors(), label_row(), LABEL_W, paint_strip(), palette_editor(), PaletteStore (+21 more)

### Community 29 - "Note"
Cohesion: 0.05
Nodes (41): Note, .ALL, AmberFolded, AnglesClamped, AnglesKept, BrightnessToDimmer, CellsDropped, CellsRepeated (+33 more)

### Community 30 - "ofl/src/lib.rs"
Cohesion: 0.10
Nodes (21): dedupe_keys(), git(), main(), qxf_files(), run(), OflError, Invalid, Json (+13 more)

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
Cohesion: 0.07
Nodes (12): ChannelRange, open_value_takes_the_highest_open_range(), RangeEffect, Closed, Color, Gobo, Open, Other (+4 more)

### Community 36 - "t"
Cohesion: 0.04
Nodes (64): kind_color(), capability_fields(), card_row(), category_label(), check(), color_label(), FileJob, Export (+56 more)

### Community 37 - "fixture_settings.rs"
Cohesion: 0.14
Nodes (11): handle(), from_pct(), HANDLE, pct(), RangeSlider, value_field(), VALUE_H, body() (+3 more)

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
Cohesion: 0.11
Nodes (27): apply_replace(), apply_to_engine(), ChannelRow, Ctx, effect_lights(), for_controls(), for_triggers(), FunctionReport (+19 more)

### Community 43 - ".end_frame"
Cohesion: 0.12
Nodes (33): alt_click(), button(), button_rect(), channel_name(), color(), describe(), describe_mapping(), fader() (+25 more)

### Community 44 - "ChannelRef"
Cohesion: 0.12
Nodes (4): lerp(), PlayingScene, count_controls(), ChannelRef

### Community 45 - "render.rs"
Cohesion: 0.05
Nodes (39): cone(), cube(), cylinder(), Mesh, meshes_are_valid(), plane(), truss(), tube() (+31 more)

### Community 46 - "DMXCraft – notes for AI assistants"
Cohesion: 0.40
Nodes (4): DMXCraft – notes for AI assistants, Orientation (save tokens), Rules, Structure

### Community 48 - "settings_window.rs"
Cohesion: 0.20
Nodes (24): ai(), audio(), AUTOSAVE_MINUTES, customize(), full_combo(), general(), HEIGHT, hint() (+16 more)

### Community 49 - "replace/tests.rs"
Cohesion: 0.20
Nodes (33): a_type_the_show_already_uses_is_not_overwritten(), cells_map_one_to_one(), cmy(), cmy_flags_and_mixed_colors(), color_wheel_to_rgb_and_back(), details_list_every_channel(), drgb(), effect_scenes_open_the_new_dimmer() (+25 more)

### Community 50 - "fx/mapping.rs"
Cohesion: 0.17
Nodes (9): every_preset_gives_colors(), glyph(), local_inside_and_outside(), MappingFx, mix(), smooth(), text_level(), transform() (+1 more)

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
Nodes (16): click_opens_a_number_for_typing(), COMPACT_W, dragging_still_counts_and_opens_nothing(), escape_leaves_the_value_alone(), FINE_STEP_MS, format(), MAX_MS, paint_unit() (+8 more)

### Community 55 - "sync/mod.rs"
Cohesion: 0.10
Nodes (19): Config, DEFAULT_OSC_PORT, find_scene(), Info, LINK_PEER_TIMEOUT, Listener, lock(), midi_timecode() (+11 more)

### Community 57 - "src/heads.rs"
Cohesion: 0.11
Nodes (26): a_layout_without_heads_turns_recognition_off(), bar(), blocks_are_found_between_master_channels(), detect_heads(), distribute_blocks(), FixtureType, grid_axes(), grid_grows_for_all_heads() (+18 more)

### Community 58 - "replace_dialog.rs"
Cohesion: 0.10
Nodes (17): dialog_keeps_its_size_and_replaces(), dim(), error_text(), function_row(), FUNCTION_W, locked_closes_the_dialog(), MAX_MOVES, Open (+9 more)

### Community 59 - "network.rs"
Cohesion: 0.11
Nodes (23): artnet_arrives_at_the_destination(), ARTNET_BROADCAST, artnet_destination(), ARTNET_LEN, artnet_packet(), artnet_packet_layout(), ARTNET_PORT, channels() (+15 more)

### Community 60 - "assist.rs"
Cohesion: 0.23
Nodes (8): apply_camera(), camera_json(), camera_views_and_values(), find_point(), quality(), quality_key(), VizView, CameraPreset

### Community 61 - "stage.rs"
Cohesion: 0.12
Nodes (25): copy_look(), fx_button(), group_pill(), GroupAction, AddSelection, Delete, New, Rename (+17 more)

### Community 65 - "Timeline"
Cohesion: 0.13
Nodes (15): Scene, audio_grid_sets_tempo_and_offset(), fade_curve_fast_then_slow(), fades(), group_moves_together_without_covering_others(), level_points_shape_the_course(), linked_blocks_stay_together(), markers_from_other_tools_get_ids_and_order() (+7 more)

### Community 66 - "control/timeline.rs"
Cohesion: 0.07
Nodes (26): audio_marks(), AUDIO_TRACK_H, DEFAULT_CLIP_MS, EDGE, grid_options(), HEADER_W, HeaderAction, Delete (+18 more)

### Community 67 - "plan_replace"
Cohesion: 0.21
Nodes (7): context(), Layout<'a>, norm(), plan_replace(), rgb_channels(), to_u8(), Tx<'a>

### Community 68 - "steps"
Cohesion: 0.10
Nodes (19): jobs, msi, runs-on, steps, name, on, push, workflow_dispatch (+11 more)

### Community 69 - "fader.rs"
Cohesion: 0.10
Nodes (16): DOT_H, Fader, FaderEvent, Changed, None, Release, ToggleFx, FaderRange (+8 more)

### Community 70 - "stage_canvas.rs"
Cohesion: 0.11
Nodes (22): AMBER, BOX, fit(), fixture_pos(), paint_effects(), paint_fixture(), paint_live_corner(), paint_shape_icon() (+14 more)

### Community 71 - "app/src/audio.rs"
Cohesion: 0.16
Nodes (14): analysis(), analyze_file(), cache_file(), DECLICK, duration_ms(), has_sound(), mp3_decoder_can_seek(), open_decoder() (+6 more)

### Community 72 - "FixtureId"
Cohesion: 0.16
Nodes (4): HeadOf, Show, .VIRTUAL_DIMMER, Fixture

### Community 73 - "feature.rs"
Cohesion: 0.11
Nodes (20): apply_levels(), block(), chaser_levels(), ChaserFx, ChaserPreset, .ALL, Fill, Inward (+12 more)

### Community 74 - "timeline/tests.rs"
Cohesion: 0.19
Nodes (15): add_menu_with_obs_lists_scenes_and_sources_in_submenus(), add_menu_without_obs_offers_the_settings_instead_of_empty_lists(), blocks_and_the_play_position_snap_to_markers(), context_menus_add_rename_and_delete_markers(), double_click_renames_marker_and_track_with_the_whole_name_selected(), dragging_moves_a_marker_past_another_and_keeps_which_is_which(), keys_jump_between_markers_and_clicks_select_them(), live_mode_can_jump_but_not_edit() (+7 more)

### Community 75 - "app.rs"
Cohesion: 0.14
Nodes (13): block_input(), Changes, Installed, Update, ControlViews, edit_preview(), load_step(), LockDialog (+5 more)

### Community 76 - "motion.rs"
Cohesion: 0.06
Nodes (36): along(), apply(), catmull(), circle_goes_round(), dist(), EaseScope, Cycle, Leg (+28 more)

### Community 77 - "engine.rs"
Cohesion: 0.12
Nodes (16): FadeState, In, Out, MAX_STEP_ADVANCES_PER_TICK, PAN_DEG_PER_S, RELEASE_DARK_MS, RELEASE_LIGHT_MS, SETTLE_MS (+8 more)

### Community 78 - "viz/mod.rs"
Cohesion: 0.12
Nodes (24): AXIS_COLORS, decode_texture(), deg_quat(), euler_matches_core_rotation(), floor_plan(), FloorShape, Handles, hit_y() (+16 more)

### Community 79 - "theme.rs"
Cohesion: 0.06
Nodes (71): accent(), accent_dim(), accent_hover(), Active, apply(), BAND_HIGH, BAND_LOW, BAND_MID (+63 more)

### Community 80 - "autosave.rs"
Cohesion: 0.18
Nodes (7): AutoSave, autosave_only_when_due_dirty_and_saved_before(), now_secs(), off(), RECOVERY_EVERY, RecoveryInfo, without_folder_nothing_pending()

### Community 81 - "AppState"
Cohesion: 0.07
Nodes (16): AppState, Focus, Bank, Effect, Scenes, Timeline, Mode, Builder (+8 more)

### Community 82 - "timecode.rs"
Cohesion: 0.12
Nodes (17): add_frames(), ARTNET_PORT, artnet_timecode(), CHASE_TOLERANCE_MS, Clock, clock_freewheels_and_holds(), ClockState, DROPOUT (+9 more)

### Community 83 - "scene_import.rs"
Cohesion: 0.11
Nodes (26): bank_row(), body(), Desk, DETAILS_H, dialog_selects_imports_and_is_one_undo_step(), find(), finish(), INDENT (+18 more)

### Community 84 - "Shuffle"
Cohesion: 0.13
Nodes (5): Engine, PlayingScene, Random, Rng, Shuffle

### Community 85 - ".ui"
Cohesion: 0.24
Nodes (4): fmt_ms(), mark_clipboard(), marker_times(), TimelineView

### Community 86 - "Obs"
Cohesion: 0.14
Nodes (8): Obs, Shared, Status, Connected, Connecting, Failed, Off, VideoPlay

### Community 87 - "ShutterEffect"
Cohesion: 0.09
Nodes (19): ShutterEffect, .ALL, Burst, Closed, Lightning, Open, Pulse, RampDown (+11 more)

### Community 88 - "devices.rs"
Cohesion: 0.08
Nodes (19): ARTNET_KEY, DeviceOutput, Driver, ArtNet, EnttecPro, OpenDmx, Sacn, Udmx (+11 more)

### Community 89 - "profile.rs"
Cohesion: 0.07
Nodes (30): current(), distributed(), fit(), beam_angle_order_gives_the_zoom_direction(), CATEGORIES, DMX_CONNECTORS, entity(), entity_text() (+22 more)

### Community 90 - "core/src/venue.rs"
Cohesion: 0.13
Nodes (10): aim_at_points_beam_to_target(), aiming_a_moving_head_inverts_its_direction(), IDENTITY, moving_head_aim(), moving_head_direction(), mul(), rotation(), rotation_order_x_then_y_then_z() (+2 more)

### Community 92 - "app.js"
Cohesion: 0.07
Nodes (68): alpha(), api(), applyTheme(), askPin(), buildTabs(), clamp(), colorOf(), contentRect() (+60 more)

### Community 93 - "runtime.rs"
Cohesion: 0.16
Nodes (11): engine_keeps_running_without_device(), output_keeps_running_after_a_panic_elsewhere(), OutputStatus, Connecting, Error, Running, Stopped, RECONNECT_DELAY (+3 more)

### Community 94 - "ChannelKind"
Cohesion: 0.06
Nodes (28): FxPreview, ChannelKind, .ALL, Amber, Blue, ColorWheel, Control, Dimmer (+20 more)

### Community 95 - "textures.rs"
Cohesion: 0.16
Nodes (22): asphalt(), brick(), carpet(), checker(), cobblestone(), concrete(), fbm(), light_wood() (+14 more)

### Community 96 - "CapabilityKind"
Cohesion: 0.06
Nodes (32): cap_for_kind(), Capability, CapabilityKind, .ALL, ColorIntensity, ColorPreset, ColorTemperature, Effect (+24 more)

### Community 97 - "pdf.rs"
Cohesion: 0.09
Nodes (9): deflate(), Doc<'a>, Font, font_name(), FontId, MISSING, SYSTEM_INFO, write_font() (+1 more)

### Community 98 - "udmx.rs"
Cohesion: 0.13
Nodes (16): CMD_SET_CHANNEL_RANGE, devices(), find(), FRAME, is_udmx(), key_of(), KEY_PREFIX, list() (+8 more)

### Community 99 - "MapPreset"
Cohesion: 0.09
Nodes (22): default_palette(), MapPreset, .ALL, Bounce, Burst, Butterfly, Explosion, Fire (+14 more)

### Community 100 - "audio_triggers.rs"
Cohesion: 0.14
Nodes (11): compute(), env_key(), EnvState, Failed, Loading, Ready, fire(), is_fader() (+3 more)

### Community 101 - "qxf.rs"
Cohesion: 0.15
Nodes (12): Physics, channel_def(), child(), convert_qxf(), converts_modes_and_kinds(), kind_from_group(), kind_from_preset(), qlc_physical() (+4 more)

### Community 102 - "show.rs"
Cohesion: 0.13
Nodes (17): address_map_marks_ranges(), aim_moving_head_respects_limits(), FixtureLimits, groups_follow_fixture_removal(), json_roundtrip(), LEGACY_UNIVERSES, id_type!, MAX_UNIVERSES (+9 more)

### Community 103 - "layout.rs"
Cohesion: 0.11
Nodes (29): ACCENT, both_variants_render_as_pdf_with_several_pages(), builtin_font(), bundled_fonts_have_the_needed_characters(), cells(), Column, columns(), fit_widths() (+21 more)

### Community 104 - "app/src/obs.rs"
Cohesion: 0.20
Nodes (12): auth_matches_obs_websocket_example(), auth_response(), b64(), browser_mode_creates_the_browser_source_and_serves_the_page(), connects_and_plays_video_block(), DRIFT_MS, engine(), fake_obs() (+4 more)

### Community 105 - "paint_item"
Cohesion: 0.16
Nodes (21): find_item(), display_label(), item_target(), item_title(), mapping_of(), content_rect(), fader_parts(), H_VALUE_W (+13 more)

### Community 106 - "Transform"
Cohesion: 0.25
Nodes (7): Transform, .ALL, Center, HorizontalSymmetry, None, Reverse, VerticalSymmetry

### Community 107 - "bridge.rs"
Cohesion: 0.24
Nodes (5): dechunk(), error_for(), forward(), not_running_gives_error_with_id(), run()

### Community 108 - "Placement"
Cohesion: 0.24
Nodes (14): core_direction_matches_visualizer(), hanging_moving_head_directions(), angles(), Calibration, CalPoint, finds_position_and_rotation_from_four_marks(), fit(), Head (+6 more)

### Community 109 - "GroupMember"
Cohesion: 0.22
Nodes (4): GroupMember, members_length(), SceneGroup, Show

### Community 110 - "BankScope"
Cohesion: 0.12
Nodes (8): duplicate_zone_copies_scenes_behind_original(), free_scenes_get_a_bank(), Group, move_scenes_between_banks(), move_zone_reorders_banks(), Show, steps_insert_remove_and_normalize(), Zone

### Community 111 - "Changelog"
Cohesion: 0.13
Nodes (14): Added, Added, Added, Added, Changed, Changelog, Fixed, Fixed (+6 more)

### Community 112 - "duration"
Cohesion: 0.09
Nodes (13): Fullscreen, MAX_WAIT, Moving, SETTLE, STABLE_FRAMES, Step, Enter, Maximize (+5 more)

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
Cohesion: 0.23
Nodes (8): axes(), Face, FaceDrag, faces(), hit(), MIN_LEN, paint(), SIZE

### Community 118 - "TouchKind"
Cohesion: 0.18
Nodes (8): TouchKind, Button, Color, Fader, Knob, Label, Tracking, Xy

### Community 119 - "Quality"
Cohesion: 0.20
Nodes (7): Quality, .ALL, High, Low, Medium, Ultra, QualityParams

### Community 120 - "osc.rs"
Cohesion: 0.20
Nodes (16): cmd(), decode(), decode_into(), decodes_messages_and_bundles(), encode(), message(), OscArg, Bool (+8 more)

### Community 121 - "convert.rs"
Cohesion: 0.13
Nodes (27): angle_range(), capabilities(), channel_kind(), convert_fixture(), default_value(), degrees(), fine_aliases(), kinds() (+19 more)

### Community 122 - "Settings"
Cohesion: 0.15
Nodes (6): cable_belongs_to_one_universe(), default_instance_name(), hidden_tabs_from_old_setting(), last_tab_stays(), RECENT_MAX, Settings

### Community 123 - "gltf_import.rs"
Cohesion: 0.15
Nodes (9): linear_to_srgb(), load(), loads_base_color_texture(), loads_embedded_triangle_with_node_transform(), MAX_TRIANGLES, percent_decode(), RawPart, smooth_normals() (+1 more)

### Community 125 - "output/src/lib.rs"
Cohesion: 0.13
Nodes (5): OutputConfig, OutputKind, .ALL, Devices, Simulation

### Community 126 - "Sync"
Cohesion: 0.20
Nodes (8): artnet_timecode_arrives_over_udp(), listen(), ListenStatus, Error, Listening, Off, osc_arrives_over_udp(), Sync

### Community 127 - "plan"
Cohesion: 0.29
Nodes (7): plan, publishing, tag, tag-flag, env, outputs, runs-on

### Community 128 - "VizView"
Cohesion: 0.08
Nodes (18): DialogKind, ImportEv2, ImportModel, LoadTexture, LoadVenue, SaveVenue, Mode, Build (+10 more)

### Community 129 - "Command"
Cohesion: 0.15
Nodes (14): Command, Bank, BankStep, Blackout, Master, SceneFlash, SceneGo, SceneStop (+6 more)

### Community 130 - "global.rs"
Cohesion: 0.23
Nodes (15): apply(), button(), fader(), hidden_tracking_follow_works(), Input, Press, Value, MAX_HEIGHT (+7 more)

### Community 131 - "icon_library.rs"
Cohesion: 0.24
Nodes (4): glyph(), LIBRARY, paint(), ICON_FAMILY

### Community 132 - "CurveShape"
Cohesion: 0.14
Nodes (13): CurveShape, .ALL, Custom, InverseRamp, Pulse, Ramp, Random, Sine (+5 more)

### Community 133 - "ColorPreset"
Cohesion: 0.17
Nodes (10): ColorPreset, .ALL, Burst, KnightRider, Perlin, Plasma, Rainbow, RandomFill (+2 more)

### Community 134 - "ofl-bundle.rs"
Cohesion: 0.47
Nodes (3): git(), main(), run()

### Community 135 - "EffectKind"
Cohesion: 0.07
Nodes (17): EffectKind, .ALL, ChaserFx, ColorFx, ColorMappings, CurveFx, Mappings, MoveFx (+9 more)

### Community 137 - "i18n/mod.rs"
Cohesion: 0.13
Nodes (10): all_texts_translated(), DE, fill(), Lang, .ALL, De, En, tr! (+2 more)

### Community 138 - "mcp/src/venue.rs"
Cohesion: 0.43
Nodes (11): add_object(), add_truss_and_hang_fixture(), apply_object(), delete_objects(), get_venue(), num(), object_json(), place_fixtures() (+3 more)

### Community 139 - "Catalog"
Cohesion: 0.18
Nodes (11): Catalog, add_block_menu(), AddBlock, Audio, Obs, ObsSettings, Video, OBS_CLIP_MS (+3 more)

### Community 140 - "Stroke"
Cohesion: 0.05
Nodes (31): DipSwitch, Knob, SIZE, SWEEP, LimitPad, clip(), SceneCard, SceneCardResponse (+23 more)

### Community 141 - "control/tracking.rs"
Cohesion: 0.16
Nodes (9): bar_row(), color(), edit(), LABEL_W, LIST_W, MAX_HEIGHT, RoomMap, TrackingView (+1 more)

### Community 142 - "enttec_pro.rs"
Cohesion: 0.15
Nodes (11): END, FRAME, KEY_PREFIX, LABEL_SEND_DMX, message(), message_layout(), MESSAGE_LEN, RETRY (+3 more)

### Community 143 - "ShowError"
Cohesion: 0.32
Nodes (5): old_show_files_without_new_fields_load(), ShowError, Format, Io, Version

### Community 144 - "DeviceModel"
Cohesion: 0.13
Nodes (8): APC_MK2_PALETTE, DeviceModel, .ALL, ApcMiniMk2, Generic, matching_output(), MidiDevice, palette_lookup()

### Community 145 - "Clip"
Cohesion: 0.13
Nodes (13): paint_bands(), paint_beats(), paint_clip(), paint_segments(), paint_triggers(), track_header(), Clip, FadeCurve (+5 more)

### Community 146 - "Host"
Cohesion: 0.26
Nodes (11): Host, call_tool(), error(), handle(), handle_one(), host(), initialize(), initialize_and_list() (+3 more)

### Community 147 - "Tab"
Cohesion: 0.13
Nodes (14): SettingsWindow, sidebar(), Tab, Ai, .ALL, Audio, Customize, General (+6 more)

### Community 148 - "Function"
Cohesion: 0.12
Nodes (14): Function, .ALL, Cells, Color, Focus, Fog, Gobo, Intensity (+6 more)

### Community 150 - "ClipContent"
Cohesion: 0.12
Nodes (11): ClipContent, Audio, Group, Obs, Scene, Video, is_light(), Track (+3 more)

### Community 151 - "changelog.rs"
Cohesion: 0.21
Nodes (14): installed_changes(), EMBEDDED, Group, group_title(), parse(), plain(), SAMPLE, Section (+6 more)

### Community 152 - "AudioPlayer"
Cohesion: 0.20
Nodes (4): AudioPlayer, fader_pickup_after_reset(), has_audio(), mute_and_fade()

### Community 153 - "AudioGrid"
Cohesion: 0.21
Nodes (4): AudioAnalysis, AudioGrid, AudioSegment, grid_helpers()

### Community 154 - "updater.rs"
Cohesion: 0.08
Nodes (29): APP_NAME, client(), github_latest(), install_kind(), installed_by_msi(), InstallKind, Browser, Msi (+21 more)

### Community 155 - "app/src/profiles.rs"
Cohesion: 0.23
Nodes (10): delete(), file(), load_all(), load_user(), save(), sort(), sort_user(), today() (+2 more)

### Community 156 - "ChannelValue"
Cohesion: 0.36
Nodes (5): cv(), demo_is_valid(), demo_show(), empty_show(), ensure_builtin_types()

### Community 158 - "audio_trigger_ui.rs"
Cohesion: 0.13
Nodes (15): apply_trigger_pick(), trigger_cx(), trigger_ui(), TriggerAction, CancelPick, None, Pick, TriggerCx (+7 more)

### Community 160 - "DeckState"
Cohesion: 0.14
Nodes (9): DeckRt, DeckState, Empty, Ended, Fading, Paused, Playing, Ready (+1 more)

### Community 161 - ".row"
Cohesion: 0.22
Nodes (14): DragObjects, Tree, TreeAction, Delete, Drop, Duplicate, GroupSelection, NewFolder (+6 more)

### Community 162 - "BankScope"
Cohesion: 0.22
Nodes (7): BankScope, All, Bank, Banks, Off, OutsideBank, SceneSettings

### Community 163 - "crash.rs"
Cohesion: 0.18
Nodes (11): arm(), Armed, civil(), emergency_save(), install(), log_file(), marker_file(), MAX_LOG (+3 more)

### Community 164 - "ev2.rs"
Cohesion: 0.21
Nodes (12): Missing, argb(), DEFAULT_TRUSS_LEN, Ev2Fixture, Ev2Import, import(), imports_geometry_and_fixtures(), node() (+4 more)

### Community 165 - "Problem"
Cohesion: 0.14
Nodes (20): problem_text(), Problem, DuplicateChannel, DuplicateInMode, DuplicateMode, EmptyChannelName, EmptyMode, EmptyModeName (+12 more)

### Community 166 - "server.rs"
Cohesion: 0.21
Nodes (7): bridge_forwards_to_server(), header(), http_roundtrip(), McpServer, origin_ok(), post(), serve()

### Community 167 - "mcp.rs"
Cohesion: 0.13
Nodes (13): bridge_command(), installed_bridge(), McpLink, McpStatus, Error, Off, Running, VizJob (+5 more)

### Community 168 - ".push"
Cohesion: 0.25
Nodes (6): Analyzer, Biquad, Envelope, envelope_filters_band(), percentile(), speed_six_minutes()

### Community 169 - ".scene"
Cohesion: 0.26
Nodes (5): ImportReport, ImportTarget, Bank, NewBank, Maps

### Community 170 - "Snapshot"
Cohesion: 0.29
Nodes (6): following_is_no_undo_step(), History, LIMIT, live_values_are_undoable(), Snapshot, undo_redo_roundtrip()

### Community 171 - "Prepare"
Cohesion: 0.18
Nodes (4): drop_hint(), media_role(), paint_lead(), Prepare

### Community 172 - "WaveState"
Cohesion: 0.47
Nodes (4): WaveState, Failed, Loading, Ready

### Community 173 - "midi.rs"
Cohesion: 0.12
Nodes (10): MidiEvent, MidiHub, parse(), parses_note_and_cc(), Input, Midi, MidiMessage, Cc (+2 more)

### Community 174 - "README.md"
Cohesion: 0.25
Nodes (7): Build from source, DMX interfaces, Documentation, Features, Install, License, Screenshots

### Community 176 - "tools.rs"
Cohesion: 0.09
Nodes (73): add_clips(), add_effect(), add_fixtures(), any_obj(), apply_clip_fields(), apply_scene_fields(), base64(), boolean() (+65 more)

### Community 177 - "Arrange"
Cohesion: 0.33
Nodes (6): Arrange, AlignH, AlignV, Grid, Reset, Row

### Community 179 - "ClipAction"
Cohesion: 0.12
Nodes (17): ClipAction, ApplyGrid, Copy, Cut, Delete, Duplicate, EditScene, Grid (+9 more)

### Community 180 - "src/tracking.rs"
Cohesion: 0.28
Nodes (4): all_cells(), DEFAULT_HEIGHT, half(), white()

### Community 181 - ".show"
Cohesion: 0.22
Nodes (6): Camera, fixture_rect(), live_colors(), StageCanvas, StageInteraction, strobe_hz()

### Community 182 - "lock.rs"
Cohesion: 0.31
Nodes (7): digest(), hash_and_verify(), hash_password(), hex(), MASTER, unlocks(), verify()

### Community 183 - "scene_props.rs"
Cohesion: 0.06
Nodes (48): time_field(), advanced(), banks_of(), pick_tile(), Picker, picker_window(), PickTarget, Jump (+40 more)

### Community 184 - "Chase"
Cohesion: 0.38
Nodes (3): Chase, chase_starts_follows_and_stops(), show_with_timeline()

### Community 185 - "props.rs"
Cohesion: 0.10
Nodes (22): fold_section(), VizView, apply_placement(), apply_texture(), TexAction, Builtin, Load, Set (+14 more)

### Community 186 - "Keyboard and MIDI mapping"
Cohesion: 0.29
Nodes (6): Keyboard and MIDI mapping, Making new elements mappable, Mappable elements, Setting up MIDI controllers (Settings → MIDI), Turning mapping on, Window

### Community 187 - "AI assistant (MCP)"
Cohesion: 0.29
Nodes (6): AI assistant (MCP), Connecting, Security, Structure, Tools, Turning it on

### Community 188 - "3D visualizer"
Cohesion: 0.29
Nodes (6): 3D visualizer, Camera points, Import from Easy View 2, Next steps, Technology, Venue

### Community 189 - "Effect"
Cohesion: 0.31
Nodes (8): apply_effect(), apply_effect_hold(), feature_levels(), luma(), to_rgb(), write_colors(), ch(), Effect

### Community 190 - "Pick"
Cohesion: 0.33
Nodes (8): GizmoDrag, move_all(), Pick, Fixture, Object, sel_frame(), SelFrame, targets()

### Community 191 - "Deserialize"
Cohesion: 0.27
Nodes (7): bx(), find_box(), mp4_duration_ms(), reads_mp4_length(), VideoOutput, Browser, Media

### Community 192 - "DmxFrame"
Cohesion: 0.12
Nodes (4): addresses_are_one_based(), DmxFrame, UNIVERSE_SIZE, Engine

### Community 193 - "arc"
Cohesion: 0.25
Nodes (3): ICON_PNG, texture(), window_icon()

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
Cohesion: 0.33
Nodes (5): Example: Rekordbox with TimecodeLink, OSC input, OSC, tempo and timecode, Tempo, Timecode

### Community 198 - "Mapper"
Cohesion: 0.30
Nodes (3): is_value_control(), Mapper, Sent

### Community 200 - "toolbar.rs"
Cohesion: 0.05
Nodes (36): moved_out(), programmer_rail(), missing_alert(), window_buttons(), CANVAS_COLORS, canvas_swatches(), color_picker(), color_swatches() (+28 more)

### Community 201 - ".default"
Cohesion: 0.39
Nodes (3): add_range_until_every_value_is_used(), normalize_repairs_gaps(), ranges_always_cover_0_to_255()

### Community 202 - "Dialog<'a>"
Cohesion: 0.11
Nodes (7): Button, Dialog, Dialog<'a>, Kind, Cancel, Primary, Secondary

### Community 203 - "Touch surface"
Cohesion: 0.40
Nodes (4): Adding elements, Editing, Operating, Touch surface

### Community 204 - "Drag"
Cohesion: 0.29
Nodes (7): Drag, FadeIn, FadeOut, Lead, Left, Move, Right

### Community 205 - "Shape"
Cohesion: 0.20
Nodes (10): Shape, Box, Cylinder, Group, Model, Plane, Truss, TrussProfile (+2 more)

### Community 206 - "build-local-artifacts"
Cohesion: 0.22
Nodes (9): container, if, name, needs, runs-on, strategy, build-local-artifacts, fail-fast (+1 more)

### Community 207 - "Item"
Cohesion: 0.16
Nodes (9): Item, FixtureLink, FixtureMatch, FixtureMatchEntry, MatchRule, Address, Name, NameRemapped (+1 more)

### Community 208 - "super"
Cohesion: 0.32
Nodes (4): on_switches(), roundtrip(), switch_value(), SWITCHES

### Community 209 - "palettes.rs"
Cohesion: 0.57
Nodes (6): builtin(), load_user(), named(), NamedPalette, path(), save_user()

### Community 210 - ".check_placement"
Cohesion: 0.48
Nodes (5): PatchError, BadUniverse, OutOfRange, Overlap, UnknownType

### Community 211 - "label_tokens"
Cohesion: 0.47
Nodes (5): label_with_glyphs(), label_tokens(), LabelPart, Icon, Text

### Community 212 - "apply"
Cohesion: 0.18
Nodes (16): apply(), Cmd, Color, Press, Track, TrackToggle, Value, Xy (+8 more)

### Community 213 - "IconButton"
Cohesion: 0.16
Nodes (3): ICON_FILL_FAMILY, IconButton, paint_alert()

### Community 214 - "make"
Cohesion: 0.40
Nodes (4): builtin(), builtins_are_seamless_and_decode(), make(), render()

### Community 215 - "Layer"
Cohesion: 0.33
Nodes (4): Layer, .ALL, Blend, Cover

### Community 217 - "FilterKind"
Cohesion: 0.50
Nodes (4): FilterKind, Band, High, Low

### Community 218 - "CanvasMode"
Cohesion: 0.67
Nodes (3): CanvasMode, Edit, Select

### Community 223 - "Grip"
Cohesion: 0.40
Nodes (5): Grip, Body, Corner, EdgeX, EdgeY

### Community 225 - "Swatch"
Cohesion: 0.50
Nodes (4): Swatch, Auto, Color, Custom

### Community 230 - "views/sound.rs"
Cohesion: 0.17
Nodes (19): AUDIO_EXT, audio_files(), BAR_H, clock(), crossfade_bar(), deck_color(), DECK_H, deck_name() (+11 more)

### Community 231 - "look.rs"
Cohesion: 0.13
Nodes (24): ChannelDef, FixtureType, ft(), color_wheel_gets_nearest_slot(), is_color(), Look, LookTarget, Channel (+16 more)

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
Nodes (4): End, Measure, snap_points(), SNAP_PX

### Community 276 - "mcp/src/profiles.rs"
Cohesion: 0.12
Nodes (12): AppProfiles, DEFAULT_PORT, MemoryProfiles, ProfileStore, create_list_update_delete(), delete(), format(), get() (+4 more)

### Community 340 - "Layer"
Cohesion: 0.11
Nodes (14): ProgrammerMode, Blind, Edit, Live, items_mode(), mode_switch(), Layer, Live (+6 more)

### Community 348 - "t"
Cohesion: 0.05
Nodes (57): t(), channel_label(), combo(), hint(), LIST_H, MAP_EXT, palette_button(), pick_export() (+49 more)

## Knowledge Gaps
- **703 isolated node(s):** `Update`, `Loading`, `Loading`, `Failed`, `OpenShow` (+698 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1764 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **23 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Engine` connect `ChannelRef` to `library_panel.rs`, `global.rs`, `programmer.rs`, `Calibrate`, `.update`, `Theme`, `mcp/src/venue.rs`, `target_shape`, `Stroke`, `control/tracking.rs`, `vm116.rs`, `Host`, `mcp/src/profiles.rs`, `.marker_lane`, `AudioPlayer`, `rig.rs`, `tests.rs`, `audio_trigger_ui.rs`, `core/src/lib.rs`, `crash.rs`, `t`, `mcp.rs`, `FixtureAction`, `scene_grid.rs`, `Snapshot`, `.end_frame`, `ChannelRef`, `replace.rs`, `DmxCraftApp`, `settings_window.rs`, `tools.rs`, `remote/mod.rs`, `sync/mod.rs`, `scene_props.rs`, `src/heads.rs`, `replace_dialog.rs`, `Chase`, `stage.rs`, `DmxFrame`, `control/timeline.rs`, `Mapper`, `app/src/audio.rs`, `stage_canvas.rs`, `timeline/tests.rs`, `app.rs`, `engine.rs`, `timecode.rs`, `scene_import.rs`, `apply`, `.ui`, `Obs`, `Layer`, `Shuffle`, `t`, `runtime.rs`, `audio_triggers.rs`, `show.rs`, `app/src/obs.rs`, `paint_item`, `BankScope`, `duration`, `Sync`?**
  _High betweenness centrality (0.103) - this node is a cross-community bridge._
- **Are the 228 inferred relationships involving `t()` (e.g. with `.apply_menu()` and `.autosave_tick()`) actually correct?**
  _`t()` has 228 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Update`, `Loading`, `Loading` to the rest of the system?**
  _703 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `SoundPlayer` be split into smaller, more focused modules?**
  _Cohesion score 0.1310483870967742 - nodes in this community are weakly interconnected._
- **Why does `t()` connect `t` to `library_panel.rs`, `programmer.rs`, `Calibrate`, `i18n/mod.rs`, `Theme`, `Catalog`, `Stroke`, `control/tracking.rs`, `viz/library.rs`, `measure.rs`, `Clip`, `Timeline`, `titlebar.rs`, `.marker_lane`, `Serialize`, `changelog.rs`, `app/src/profiles.rs`, `fx_ui.rs`, `audio_trigger_ui.rs`, `missing_audio.rs`, `.row`, `t`, `fixture_settings.rs`, `FixtureAction`, `scene_grid.rs`, `.end_frame`, `Prepare`, `DmxCraftApp`, `settings_window.rs`, `scene_props.rs`, `props.rs`, `replace_dialog.rs`, `stage.rs`, `control/timeline.rs`, `fader.rs`, `stage_canvas.rs`, `toolbar.rs`, `app.rs`, `viz/mod.rs`, `palettes.rs`, `scene_import.rs`, `Layer`, `.ui`, `make`, `textures.rs`, `views/sound.rs`, `layout.rs`, `paint_item`, `snap.rs`, `Designed`, `patch_export.rs`, `file_dialog.rs`, `Quality`, `Settings`?**
  _High betweenness centrality (0.103) - this node is a cross-community bridge._
- **Should `library_panel.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.06431372549019608 - nodes in this community are weakly interconnected._
- **Why does `Show` connect `BankScope` to `import.rs`, `core/src/venue.rs`, `SoundBoard`, `EffectKind`, `fx.rs`, `.update`, `ChannelRef`, `target_shape`, `control/tracking.rs`, `Stroke`, `ShowError`, `measure.rs`, `Timeline`, `Control`, `rig.rs`, `tests.rs`, `ChannelValue`, `ofl/src/lib.rs`, `missing_audio.rs`, `core/src/lib.rs`, `fixture_settings.rs`, `FixtureAction`, `scene_grid.rs`, `Snapshot`, `.end_frame`, `ChannelRef`, `replace.rs`, `DmxCraftApp`, `tools.rs`, `replace/tests.rs`, `remote/mod.rs`, `TouchLayout`, `.show`, `src/tracking.rs`, `sync/mod.rs`, `scene_props.rs`, `src/heads.rs`, `replace_dialog.rs`, `Effect`, `Pick`, `Timeline`, `plan_replace`, `stage_canvas.rs`, `FixtureId`, `feature.rs`, `timeline/tests.rs`, `app.rs`, `motion.rs`, `engine.rs`, `viz/mod.rs`, `theme.rs`, `autosave.rs`, `.check_placement`, `scene_import.rs`, `apply`, `timecode.rs`, `t`, `runtime.rs`, `ChannelKind`, `show.rs`, `layout.rs`, `app/src/obs.rs`, `paint_item`, `look.rs`, `Placement`, `GroupMember`, `duration`, `snap.rs`, `patch_export.rs`, `Object`?**
  _High betweenness centrality (0.094) - this node is a cross-community bridge._