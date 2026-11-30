# Graph Report - DmxCraft  (2026-11-30)

## Corpus Check
- 198 files · ~409,738 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 22 file(s) not represented in the graph (top: (none) 5, .ttf 4, .ico 2)

## Summary
- 5581 nodes · 14202 edges · 231 communities (209 shown, 22 thin omitted)
- Extraction: 96% EXTRACTED · 4% INFERRED · 0% AMBIGUOUS · INFERRED: 581 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `0038dd03`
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
- outline.rs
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
- views/touch.rs
- dmxcraft
- core/src/lib.rs
- t
- View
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
- MenuAction
- replace_dialog.rs
- network.rs
- assist.rs
- stage.rs
- Knob<'a>
- dialog.rs
- Timeline
- control/timeline.rs
- plan_replace
- steps
- fader.rs
- stage_canvas.rs
- app/src/audio.rs
- Show
- feature.rs
- TouchView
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
- call
- advanced.rs
- ShutterEffect
- devices.rs
- profile.rs
- paint_clip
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
- patch_grid.rs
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
- OutputKind
- Sync
- plan
- VizView
- Command
- global.rs
- icon_library.rs
- CurveShape
- ColorPreset
- qlc-bundle.rs
- EffectKind
- ViewCtx
- i18n/mod.rs
- mcp/src/venue.rs
- .ui
- Theme
- control/tracking.rs
- enttec_pro.rs
- ShowError
- DeviceModel
- Clip
- Host
- Tab
- Function
- MoveFx
- Easing
- scene_card.rs
- .effects_tab
- ok
- updater.rs
- app/src/profiles.rs
- ChannelValue
- plain
- audio_trigger_ui.rs
- FxHasher
- DeckState
- Mode
- BankScope
- crash.rs
- ev2.rs
- Problem
- server.rs
- mcp.rs
- UpdateBadge
- MoveShape
- Snapshot
- Driver
- WaveState
- midi.rs
- README.md
- tools.rs
- stage_editor.rs
- ClipAction
- src/tracking.rs
- Camera
- ScenePropsView
- scene_props.rs
- Chase
- props.rs
- Keyboard and MIDI mapping
- AI assistant (MCP)
- 3D visualizer
- Effect
- SceneKind
- TriggerBand
- .apply_tracking
- arc
- SOUND tab
- super
- env
- OSC, tempo and timecode
- .feedback
- de.rs
- toolbar.rs
- Capability
- Dialog<'a>
- Touch surface
- Drag
- drag.rs
- build-local-artifacts
- MatchRule
- Cmd
- IconButton
- Grip
- color_picker.rs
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
- FontId
- with
- measure.rs
- mcp/src/profiles.rs
- Layer
- AppState

## God Nodes (most connected - your core abstractions)
1. `Ui` - 319 edges
2. `Engine` - 295 edges
3. `t()` - 276 edges
4. `Show` - 239 edges
5. `AppState` - 145 edges
6. `Icon` - 121 edges
7. `ViewCtx` - 102 edges
8. `Timeline` - 91 edges
9. `ChannelKind` - 85 edges
10. `FixtureType` - 84 edges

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

## Communities (231 total, 22 thin omitted)

### Community 1 - "library_panel.rs"
Cohesion: 0.09
Nodes (23): LibraryDrag, BuilderRequest, Edit, New, Open, Template, template(), builtin_types() (+15 more)

### Community 2 - "DmxOutput"
Cohesion: 0.06
Nodes (11): addresses_are_one_based(), DmxFrame, UNIVERSE_SIZE, NullOutput, RecordingOutput, DmxOutput, OutputConfig, OutputError (+3 more)

### Community 3 - "import.rs"
Cohesion: 0.12
Nodes (37): Item, address_wins_over_name_and_every_fixture_is_used_once(), by_name(), cv(), empty(), FixtureLink, FixtureMatch, FixtureMatchEntry (+29 more)

### Community 4 - "core/src/venue.rs"
Cohesion: 0.08
Nodes (20): renumber(), duplicate_object(), aiming_a_moving_head_inverts_its_direction(), Environment, fixture_folders_are_exclusive(), FixtureFolder, hang_below_nearest_truss(), IDENTITY (+12 more)

### Community 5 - "programmer.rs"
Cohesion: 0.12
Nodes (34): Category, All, Beam, Color, Dimmer, Gobo, .ITEMS, category_list() (+26 more)

### Community 6 - "SoundBoard"
Cohesion: 0.13
Nodes (11): Deck, DECKS, default_board_is_not_saved_and_old_shows_load(), file_name(), MIN_WIDTH, Pad, pad_grid_keeps_used_pads(), PAD_GRID_MAX (+3 more)

### Community 7 - "steps"
Cohesion: 0.09
Nodes (22): env, CARGO_TERM_COLOR, jobs, test, os, name, on, pull_request (+14 more)

### Community 8 - "fx.rs"
Cohesion: 0.18
Nodes (25): all_presets_render_every_beam(), apply(), Beam, beams(), burst_width_widens_rings(), color_span(), ColorFx, fbm() (+17 more)

### Community 9 - "app/src/obs.rs"
Cohesion: 0.06
Nodes (39): digest(), hash_and_verify(), hash_password(), hex(), MASTER, unlocks(), verify(), auth_matches_obs_websocket_example() (+31 more)

### Community 10 - "outline.rs"
Cohesion: 0.09
Nodes (25): drag_row(), DragFixtures, DragObjects, drop_marker(), move_objects(), moving_into_rotated_group_keeps_world_place(), natural(), natural_order() (+17 more)

### Community 12 - "target_shape"
Cohesion: 0.13
Nodes (28): bank_step_wraps(), button(), channel_mapping_sets_live_value(), channel_name(), describe(), describe_mapping(), fire(), fixed_channels_work_without_selection() (+20 more)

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
Nodes (14): INPUT_H, FLAG_W, MARKER_H, marker_label(), marker_lane_h(), marker_times(), MarkerUi, PASSED_MS (+6 more)

### Community 19 - "titlebar.rs"
Cohesion: 0.12
Nodes (31): audio_control(), AudioInfo, clip(), delete(), HEIGHT, k(), levels(), load_meter() (+23 more)

### Community 20 - "Control"
Cohesion: 0.06
Nodes (33): default_feedback(), Overlay, add_find_and_json(), ButtonMode, Toggle, Value, channels_key(), Control (+25 more)

### Community 21 - "Serialize"
Cohesion: 0.08
Nodes (13): bx(), find_box(), mp4_duration_ms(), reads_mp4_length(), VideoOutput, Browser, Media, B64 (+5 more)

### Community 22 - "Icon"
Cohesion: 0.02
Nodes (85): Icon, AlignH, AlignV, ArrangeGrid, ArrangeRow, ArrowsH, Builder, Camera (+77 more)

### Community 23 - "core/src/audio.rs"
Cohesion: 0.06
Nodes (44): analyze(), Analyzer, AudioAnalysis, AudioGrid, AudioSegment, bands_separate_kick_and_hats(), bassline_and_intro_keep_the_grid(), Biquad (+36 more)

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
Cohesion: 0.10
Nodes (36): builtin(), load_user(), named(), NamedPalette, path(), save_user(), Id, color_fx_ui() (+28 more)

### Community 29 - "Note"
Cohesion: 0.05
Nodes (41): Note, .ALL, AmberFolded, AnglesClamped, AnglesKept, BrightnessToDimmer, CellsDropped, CellsRepeated (+33 more)

### Community 30 - "ofl/src/lib.rs"
Cohesion: 0.11
Nodes (16): OflError, Invalid, Json, Skip, best_match_finds_easy_view_names(), embedded_library_has_ofl_and_qlc(), embedded_library_loads(), EMBEDDED_OFL (+8 more)

### Community 31 - "missing_audio.rs"
Cohesion: 0.21
Nodes (12): AUDIO_EXT, CHECK_EVERY, file_name(), finds_missing_and_relinks_keeping_cut(), folder_search_matches_file_names(), index_folder(), missing_id(), MissingAudio (+4 more)

### Community 32 - "views/touch.rs"
Cohesion: 0.08
Nodes (32): COLORS, display_label(), Drag, Move, Resize, GAP, GRID_STEPS, item_target() (+24 more)

### Community 33 - "dmxcraft"
Cohesion: 0.80
Nodes (5): dmxcraft, dmxcraft-core, dmxcraft-mcp, dmxcraft-ofl, dmxcraft-output

### Community 34 - "core/src/lib.rs"
Cohesion: 0.07
Nodes (12): ChannelRange, open_value_takes_the_highest_open_range(), RangeEffect, Closed, Color, Gobo, Open, Other (+4 more)

### Community 36 - "t"
Cohesion: 0.06
Nodes (60): t(), kind_color(), capability_fields(), card_row(), category_label(), check(), color_label(), FileJob (+52 more)

### Community 37 - "View"
Cohesion: 0.10
Nodes (10): handle(), RangeSlider, View, body(), caption(), FixtureSettings, hanging_of(), range_row() (+2 more)

### Community 38 - "DMXCraft – UI guidelines"
Cohesion: 0.20
Nodes (9): 1. Principles, 2. Design tokens (`ui/theme.rs`), 3. Layout, 4. Components (`ui/widgets/`), 5. Interaction, 6. Text & icons, 7. UI architecture, 8. Checks before every commit (+1 more)

### Community 39 - "system_fonts.rs"
Cohesion: 0.13
Nodes (3): Emoji, install(), SystemFonts

### Community 40 - "FixtureAction"
Cohesion: 0.08
Nodes (29): apply(), FixtureAction, AddToGroup, Copy, CopyLayout, Cut, Delete, Duplicate (+21 more)

### Community 41 - "scene_grid.rs"
Cohesion: 0.07
Nodes (53): select_all(), programmer_values(), Action, Bank, Compact, CreateSuper, Delete, DuplicateScene (+45 more)

### Community 42 - "replace.rs"
Cohesion: 0.10
Nodes (28): ChannelDef, nearest_slot(), apply_replace(), apply_to_engine(), ChannelRow, count_controls(), Ctx, effect_lights() (+20 more)

### Community 43 - ".end_frame"
Cohesion: 0.14
Nodes (21): alt_click(), button_rect(), fader(), fader_channels(), fires_id(), in_rotated(), is_value_control(), overlay_id() (+13 more)

### Community 44 - "ChannelRef"
Cohesion: 0.11
Nodes (3): lerp(), PlayingScene, ChannelRef

### Community 45 - "render.rs"
Cohesion: 0.05
Nodes (39): cone(), cube(), cylinder(), Mesh, meshes_are_valid(), plane(), truss(), tube() (+31 more)

### Community 46 - "DMXCraft – notes for AI assistants"
Cohesion: 0.40
Nodes (4): DMXCraft – notes for AI assistants, Orientation (save tokens), Rules, Structure

### Community 47 - "DmxCraftApp"
Cohesion: 0.16
Nodes (3): DmxCraftApp, fill_types(), RecoveryInfo

### Community 48 - "settings_window.rs"
Cohesion: 0.20
Nodes (27): ai(), audio(), AUTOSAVE_MINUTES, customize(), full_combo(), general(), HEIGHT, hint() (+19 more)

### Community 49 - "replace/tests.rs"
Cohesion: 0.20
Nodes (33): a_type_the_show_already_uses_is_not_overwritten(), cells_map_one_to_one(), cmy(), cmy_flags_and_mixed_colors(), color_wheel_to_rgb_and_back(), details_list_every_channel(), drgb(), effect_scenes_open_the_new_dimmer() (+25 more)

### Community 50 - "fx/mapping.rs"
Cohesion: 0.18
Nodes (10): every_preset_gives_colors(), glyph(), local_inside_and_outside(), MappingFx, mix(), smooth(), text_level(), transform() (+2 more)

### Community 51 - "remote/mod.rs"
Cohesion: 0.07
Nodes (38): addresses(), APP_JS, apply(), CLIENT_TIMEOUT, DEFAULT_PORT, find_item(), FONT_ICONS, FONT_TEXT (+30 more)

### Community 52 - "TouchLayout"
Cohesion: 0.16
Nodes (8): images_are_pruned_and_old_integer_positions_load(), items_find_free_spots(), json_roundtrip_and_cleanup(), LONG_PRESS_MS, pages_can_be_reordered(), TouchImage, TouchLayout, TouchPage

### Community 53 - "send_frame"
Cohesion: 0.10
Nodes (16): Box<dyn serialport::SerialPort>, BREAK, DMX_BAUD, DmxLine, frame_is_break_mark_startcode_and_512_channels(), frame_over_pseudo_terminal(), FRAME_TIME, FTDI_VENDOR_ID (+8 more)

### Community 54 - "time_field.rs"
Cohesion: 0.12
Nodes (18): click_opens_a_number_for_typing(), COMPACT_W, dragging_still_counts_and_opens_nothing(), escape_leaves_the_value_alone(), FINE_STEP_MS, format(), MAX_MS, paint_unit() (+10 more)

### Community 55 - "sync/mod.rs"
Cohesion: 0.10
Nodes (19): Config, DEFAULT_OSC_PORT, find_scene(), Info, LINK_PEER_TIMEOUT, Listener, lock(), midi_timecode() (+11 more)

### Community 57 - "MenuAction"
Cohesion: 0.07
Nodes (27): MenuAction, About, AudioFade, AudioMute, CheckUpdates, DmxLevels, ExportPatchList, ImportScenes (+19 more)

### Community 58 - "replace_dialog.rs"
Cohesion: 0.07
Nodes (32): add_menu_with_obs_lists_scenes_and_sources_in_submenus(), add_menu_without_obs_offers_the_settings_instead_of_empty_lists(), blocks_and_the_play_position_snap_to_markers(), context_menus_add_rename_and_delete_markers(), double_click_renames_marker_and_track_with_the_whole_name_selected(), dragging_moves_a_marker_past_another_and_keeps_which_is_which(), keys_jump_between_markers_and_clicks_select_them(), live_mode_can_jump_but_not_edit() (+24 more)

### Community 59 - "network.rs"
Cohesion: 0.10
Nodes (25): ARTNET_KEY, SACN_KEY, artnet_arrives_at_the_destination(), ARTNET_BROADCAST, artnet_destination(), ARTNET_LEN, artnet_packet(), artnet_packet_layout() (+17 more)

### Community 60 - "assist.rs"
Cohesion: 0.12
Nodes (10): apply_camera(), camera_json(), camera_views_and_values(), find_point(), quality(), quality_key(), VizView, OrbitCamera (+2 more)

### Community 61 - "stage.rs"
Cohesion: 0.13
Nodes (24): copy_look(), fx_button(), group_pill(), GroupAction, AddSelection, Delete, New, Rename (+16 more)

### Community 63 - "dialog.rs"
Cohesion: 0.09
Nodes (9): body(), Button, Dialog, DialogResult, FOOTER_H, FooterButton, HEADER_H, LABEL_W (+1 more)

### Community 65 - "Timeline"
Cohesion: 0.08
Nodes (26): Scene, audio_grid_sets_tempo_and_offset(), ClipContent, Audio, Group, Obs, Scene, Video (+18 more)

### Community 66 - "control/timeline.rs"
Cohesion: 0.08
Nodes (21): audio_marks(), AUDIO_TRACK_H, DEFAULT_CLIP_MS, EDGE, fmt_ms(), HEADER_W, LANE_H, LaneDrag (+13 more)

### Community 67 - "plan_replace"
Cohesion: 0.16
Nodes (11): context(), Layout<'a>, MIX, NAMED, norm(), plan_replace(), rgb_channels(), SAME (+3 more)

### Community 68 - "steps"
Cohesion: 0.10
Nodes (19): jobs, msi, runs-on, steps, name, on, push, workflow_dispatch (+11 more)

### Community 69 - "fader.rs"
Cohesion: 0.10
Nodes (17): DOT_H, Fader, FADER_W, FaderEvent, Changed, None, Release, ToggleFx (+9 more)

### Community 70 - "stage_canvas.rs"
Cohesion: 0.11
Nodes (25): AMBER, BOX, fit(), fixture_pos(), fixture_rect(), live_colors(), paint_effects(), paint_fixture() (+17 more)

### Community 71 - "app/src/audio.rs"
Cohesion: 0.10
Nodes (18): analysis(), analyze_file(), AudioPlayer, cache_file(), DECLICK, duration_ms(), fader_pickup_after_reset(), has_audio() (+10 more)

### Community 72 - "Show"
Cohesion: 0.13
Nodes (10): aim_moving_head_respects_limits(), .VIRTUAL_DIMMER, Fixture, Group, PatchError, BadUniverse, OutOfRange, Overlap (+2 more)

### Community 73 - "feature.rs"
Cohesion: 0.11
Nodes (20): apply_levels(), block(), chaser_levels(), ChaserFx, ChaserPreset, .ALL, Fill, Inward (+12 more)

### Community 74 - "TouchView"
Cohesion: 0.15
Nodes (9): section_header(), add_page(), icon_picker(), ImageTarget, Page, pick_image(), prepare_image(), swatch_row() (+1 more)

### Community 75 - "app.rs"
Cohesion: 0.11
Nodes (15): block_input(), Changes, Installed, Update, ControlViews, edit_preview(), load_step(), LockDialog (+7 more)

### Community 76 - "motion.rs"
Cohesion: 0.17
Nodes (13): along(), catmull(), dist(), insert_and_remove_points(), lerp(), points_jump(), points_travel_the_closed_path(), proj() (+5 more)

### Community 77 - "engine.rs"
Cohesion: 0.16
Nodes (13): FadeState, In, Out, MAX_STEP_ADVANCES_PER_TICK, PAN_DEG_PER_S, RELEASE_DARK_MS, RELEASE_LIGHT_MS, SETTLE_MS (+5 more)

### Community 78 - "viz/mod.rs"
Cohesion: 0.12
Nodes (28): AXIS_COLORS, decode_texture(), deg_quat(), euler_matches_core_rotation(), floor_plan(), FloorShape, GizmoDrag, hit_y() (+20 more)

### Community 79 - "theme.rs"
Cohesion: 0.06
Nodes (71): accent(), accent_dim(), accent_hover(), Active, apply(), BAND_HIGH, BAND_LOW, BAND_MID (+63 more)

### Community 80 - "autosave.rs"
Cohesion: 0.19
Nodes (6): AutoSave, autosave_only_when_due_dirty_and_saved_before(), now_secs(), off(), RECOVERY_EVERY, without_folder_nothing_pending()

### Community 81 - "AppState"
Cohesion: 0.10
Nodes (8): AppState, Focus, Bank, Effect, Scenes, Timeline, PatchForm, TimelineView

### Community 82 - "timecode.rs"
Cohesion: 0.12
Nodes (17): add_frames(), ARTNET_PORT, artnet_timecode(), CHASE_TOLERANCE_MS, Clock, clock_freewheels_and_holds(), ClockState, DROPOUT (+9 more)

### Community 83 - "scene_import.rs"
Cohesion: 0.10
Nodes (27): bank_row(), body(), Desk, DETAILS_H, dialog_selects_imports_and_is_one_undo_step(), find(), finish(), INDENT (+19 more)

### Community 84 - "Shuffle"
Cohesion: 0.13
Nodes (5): Engine, PlayingScene, Random, Rng, Shuffle

### Community 85 - "call"
Cohesion: 0.31
Nodes (18): add_effect(), call(), changed_scene(), create_scene(), create_super_scene(), dmx_output(), existing_fixtures(), get_scene() (+10 more)

### Community 86 - "advanced.rs"
Cohesion: 0.19
Nodes (13): advanced(), banks_of(), pick_tile(), Picker, picker_window(), PickTarget, Jump, Protect (+5 more)

### Community 87 - "ShutterEffect"
Cohesion: 0.09
Nodes (19): ShutterEffect, .ALL, Burst, Closed, Lightning, Open, Pulse, RampDown (+11 more)

### Community 88 - "devices.rs"
Cohesion: 0.13
Nodes (10): DeviceOutput, health_with(), list_devices(), missing_devices_are_reported_not_fatal(), network_outputs_are_always_listed(), NetworkConfig, open_without_assignment_fails_clearly(), run_worker() (+2 more)

### Community 89 - "profile.rs"
Cohesion: 0.09
Nodes (20): beam_angle_order_gives_the_zoom_direction(), CATEGORIES, DMX_CONNECTORS, entity(), entity_text(), fine_names(), fixture_types_detect_kinds_and_keep_keys(), import_real_ofl_with_16bit_ranges() (+12 more)

### Community 90 - "paint_clip"
Cohesion: 0.22
Nodes (12): HeaderAction, Delete, Duplicate, ExpandAll, Insert, Toggle, paint_bands(), paint_beats() (+4 more)

### Community 92 - "app.js"
Cohesion: 0.07
Nodes (68): alpha(), api(), applyTheme(), askPin(), buildTabs(), clamp(), colorOf(), contentRect() (+60 more)

### Community 93 - "runtime.rs"
Cohesion: 0.16
Nodes (11): engine_keeps_running_without_device(), output_keeps_running_after_a_panic_elsewhere(), OutputStatus, Connecting, Error, Running, Stopped, RECONNECT_DELAY (+3 more)

### Community 94 - "ChannelKind"
Cohesion: 0.06
Nodes (26): ChannelKind, .ALL, Amber, Blue, ColorWheel, Control, Dimmer, Fan (+18 more)

### Community 95 - "textures.rs"
Cohesion: 0.12
Nodes (28): asphalt(), brick(), builtin(), builtins_are_seamless_and_decode(), carpet(), checker(), cobblestone(), concrete() (+20 more)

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
Cohesion: 0.09
Nodes (22): default_palette(), MapPreset, .ALL, Bounce, Burst, Butterfly, Explosion, Fire (+14 more)

### Community 100 - "audio_triggers.rs"
Cohesion: 0.13
Nodes (11): compute(), env_key(), EnvState, Failed, Loading, Ready, fire(), is_fader() (+3 more)

### Community 101 - "qxf.rs"
Cohesion: 0.14
Nodes (12): Physics, channel_def(), child(), convert_qxf(), converts_modes_and_kinds(), kind_from_group(), kind_from_preset(), qlc_physical() (+4 more)

### Community 102 - "show.rs"
Cohesion: 0.14
Nodes (16): address_map_marks_ranges(), FixtureLimits, groups_follow_fixture_removal(), json_roundtrip(), LEGACY_UNIVERSES, id_type!, MAX_UNIVERSES, next_free_address_skips_used() (+8 more)

### Community 103 - "layout.rs"
Cohesion: 0.14
Nodes (20): ACCENT, both_variants_render_as_pdf_with_several_pages(), builtin_font(), bundled_fonts_have_the_needed_characters(), fit_widths(), INK, MUTED, NOTO_SEMIBOLD (+12 more)

### Community 104 - "patch_grid.rs"
Cohesion: 0.21
Nodes (12): CELL_H_MAX, CELL_H_MIN, clip(), COLUMNS, Drag, GridMode, Output, Patch (+4 more)

### Community 105 - "paint_item"
Cohesion: 0.20
Nodes (17): content_rect(), fader_parts(), H_VALUE_W, icons_only(), label_galley(), label_with_glyphs(), led_color(), paint_cover() (+9 more)

### Community 106 - "Transform"
Cohesion: 0.25
Nodes (7): Transform, .ALL, Center, HorizontalSymmetry, None, Reverse, VerticalSymmetry

### Community 107 - "bridge.rs"
Cohesion: 0.27
Nodes (5): dechunk(), error_for(), forward(), not_running_gives_error_with_id(), run()

### Community 108 - "Placement"
Cohesion: 0.20
Nodes (15): core_direction_matches_visualizer(), hanging_moving_head_directions(), angles(), Calibration, CalPoint, finds_position_and_rotation_from_four_marks(), fit(), Head (+7 more)

### Community 109 - "GroupMember"
Cohesion: 0.22
Nodes (4): GroupMember, members_length(), SceneGroup, Show

### Community 110 - "BankScope"
Cohesion: 0.10
Nodes (8): duplicate_zone_copies_scenes_behind_original(), free_scenes_get_a_bank(), move_scenes_between_banks(), move_zone_reorders_banks(), Step, steps_insert_remove_and_normalize(), super_scene_has_no_values_of_its_own(), Zone

### Community 111 - "Changelog"
Cohesion: 0.17
Nodes (11): Added, Added, Added, Changed, Changelog, Fixed, Fixed, Unreleased (+3 more)

### Community 112 - "duration"
Cohesion: 0.12
Nodes (10): Fullscreen, MAX_WAIT, Moving, SETTLE, STABLE_FRAMES, Step, Enter, Maximize (+2 more)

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
Cohesion: 0.15
Nodes (9): add_tile(), TouchKind, Button, Color, Fader, Knob, Label, Tracking (+1 more)

### Community 119 - "Quality"
Cohesion: 0.25
Nodes (6): Quality, .ALL, High, Low, Medium, Ultra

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

### Community 125 - "OutputKind"
Cohesion: 0.29
Nodes (4): OutputKind, .ALL, Devices, Simulation

### Community 126 - "Sync"
Cohesion: 0.20
Nodes (8): artnet_timecode_arrives_over_udp(), listen(), ListenStatus, Error, Listening, Off, osc_arrives_over_udp(), Sync

### Community 127 - "plan"
Cohesion: 0.29
Nodes (7): plan, publishing, tag, tag-flag, env, outputs, runs-on

### Community 128 - "VizView"
Cohesion: 0.12
Nodes (10): Mode, Build, Live, VizView, FixtureSort, Address, Name, OutlineTab (+2 more)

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

### Community 134 - "qlc-bundle.rs"
Cohesion: 0.22
Nodes (8): git(), main(), run(), dedupe_keys(), git(), main(), qxf_files(), run()

### Community 135 - "EffectKind"
Cohesion: 0.14
Nodes (13): EffectKind, .ALL, ChaserFx, ColorFx, ColorMappings, CurveFx, Mappings, MoveFx (+5 more)

### Community 136 - "ViewCtx"
Cohesion: 0.16
Nodes (7): ViewCtx, Calibrate, VizView, apply_placement(), targets(), aim_fixtures(), VizView

### Community 137 - "i18n/mod.rs"
Cohesion: 0.12
Nodes (10): all_texts_translated(), DE, fill(), Lang, .ALL, De, En, tr! (+2 more)

### Community 138 - "mcp/src/venue.rs"
Cohesion: 0.43
Nodes (11): add_object(), add_truss_and_hang_fixture(), apply_object(), delete_objects(), get_venue(), num(), object_json(), place_fixtures() (+3 more)

### Community 139 - ".ui"
Cohesion: 0.08
Nodes (29): add_block_menu(), AddBlock, Audio, Obs, ObsSettings, Video, default_media_track(), free_media_track() (+21 more)

### Community 140 - "Theme"
Cohesion: 0.05
Nodes (35): Theme, .ALL, Contrast, Daylight, Ember, Midnight, Night, Paper (+27 more)

### Community 141 - "control/tracking.rs"
Cohesion: 0.18
Nodes (8): bar_row(), color(), edit(), LABEL_W, LIST_W, MAX_HEIGHT, RoomMap, TrackingView

### Community 142 - "enttec_pro.rs"
Cohesion: 0.15
Nodes (11): END, FRAME, KEY_PREFIX, LABEL_SEND_DMX, message(), message_layout(), MESSAGE_LEN, RETRY (+3 more)

### Community 143 - "ShowError"
Cohesion: 0.27
Nodes (5): old_show_files_without_new_fields_load(), ShowError, Format, Io, Version

### Community 144 - "DeviceModel"
Cohesion: 0.12
Nodes (9): channel_label(), APC_MK2_PALETTE, DeviceModel, .ALL, ApcMiniMk2, Generic, matching_output(), MidiDevice (+1 more)

### Community 145 - "Clip"
Cohesion: 0.09
Nodes (12): Clip, FadeCurve, .ALL, FastSlow, Linear, SlowFast, Smooth, Layer (+4 more)

### Community 146 - "Host"
Cohesion: 0.26
Nodes (11): Host, call_tool(), error(), handle(), handle_one(), host(), initialize(), initialize_and_list() (+3 more)

### Community 147 - "Tab"
Cohesion: 0.13
Nodes (14): SettingsWindow, sidebar(), Tab, Ai, .ALL, Audio, Customize, General (+6 more)

### Community 148 - "Function"
Cohesion: 0.12
Nodes (14): Function, .ALL, Cells, Color, Focus, Fog, Gobo, Intensity (+6 more)

### Community 149 - "MoveFx"
Cohesion: 0.21
Nodes (4): apply(), circle_goes_round(), local_roundtrip(), MoveFx

### Community 150 - "Easing"
Cohesion: 0.14
Nodes (12): EaseScope, Cycle, Leg, Easing, .ALL, Custom, EaseIn, EaseInOut (+4 more)

### Community 151 - "scene_card.rs"
Cohesion: 0.23
Nodes (6): CARD_H, clip(), COMPACT_H, SceneCard, SceneCardResponse, STRIP_W

### Community 152 - ".effects_tab"
Cohesion: 0.21
Nodes (7): effect_tiles(), FxFile, import_fx(), remove_effect(), steps_table(), fit_mapping(), single_block()

### Community 153 - "ok"
Cohesion: 0.36
Nodes (10): failed_super_scene_leaves_nothing(), full_workflow(), helpful_errors(), host(), import_scenes_from_a_file(), obs_action_clips(), ok(), random_scene_options_via_settings() (+2 more)

### Community 154 - "updater.rs"
Cohesion: 0.06
Nodes (43): installed_changes(), EMBEDDED, Group, group_title(), parse(), plain(), SAMPLE, Section (+35 more)

### Community 155 - "app/src/profiles.rs"
Cohesion: 0.23
Nodes (10): delete(), file(), load_all(), load_user(), save(), sort(), sort_user(), today() (+2 more)

### Community 156 - "ChannelValue"
Cohesion: 0.33
Nodes (6): cv(), demo_is_valid(), demo_show(), empty_show(), ensure_builtin_types(), ChannelValue

### Community 157 - "plain"
Cohesion: 0.38
Nodes (8): cells(), Column, columns(), plain(), Style, Table, PatchRow, Doc

### Community 158 - "audio_trigger_ui.rs"
Cohesion: 0.21
Nodes (10): apply_trigger_pick(), trigger_cx(), trigger_ui(), TriggerAction, CancelPick, None, Pick, TriggerCx (+2 more)

### Community 160 - "DeckState"
Cohesion: 0.15
Nodes (9): DeckRt, DeckState, Empty, Ended, Fading, Paused, Playing, Ready (+1 more)

### Community 161 - "Mode"
Cohesion: 0.18
Nodes (8): Mode, Builder, Control, Setup, Sound, .TABS, Touch, Visualizer

### Community 162 - "BankScope"
Cohesion: 0.20
Nodes (7): BankScope, All, Bank, Banks, Off, OutsideBank, SceneSettings

### Community 163 - "crash.rs"
Cohesion: 0.18
Nodes (11): arm(), Armed, civil(), emergency_save(), install(), log_file(), marker_file(), MAX_LOG (+3 more)

### Community 164 - "ev2.rs"
Cohesion: 0.11
Nodes (22): Missing, argb(), DEFAULT_TRUSS_LEN, Ev2Fixture, Ev2Import, import(), imports_geometry_and_fixtures(), node() (+14 more)

### Community 165 - "Problem"
Cohesion: 0.15
Nodes (19): problem_text(), Problem, DuplicateChannel, DuplicateInMode, DuplicateMode, EmptyChannelName, EmptyMode, EmptyModeName (+11 more)

### Community 166 - "server.rs"
Cohesion: 0.21
Nodes (7): bridge_forwards_to_server(), header(), http_roundtrip(), McpServer, origin_ok(), post(), serve()

### Community 167 - "mcp.rs"
Cohesion: 0.13
Nodes (13): bridge_command(), installed_bridge(), McpLink, McpStatus, Error, Off, Running, VizJob (+5 more)

### Community 168 - "UpdateBadge"
Cohesion: 0.29
Nodes (7): UpdateBadge, Available, Busy, Error, Installed, InstallerStarted, None

### Community 169 - "MoveShape"
Cohesion: 0.22
Nodes (7): MoveShape, .ALL, Circle, Curve, Line, Points, Polygon

### Community 170 - "Snapshot"
Cohesion: 0.29
Nodes (6): following_is_no_undo_step(), History, LIMIT, live_values_are_undoable(), Snapshot, undo_redo_roundtrip()

### Community 171 - "Driver"
Cohesion: 0.20
Nodes (7): Driver, ArtNet, EnttecPro, OpenDmx, Sacn, Udmx, Vm116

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
Cohesion: 0.10
Nodes (42): add_clips(), add_fixtures(), any_obj(), apply_clip_fields(), apply_scene_fields(), base64(), boolean(), build_steps() (+34 more)

### Community 177 - "stage_editor.rs"
Cohesion: 0.10
Nodes (17): CanvasMode, Edit, Select, StageCanvas, MenuPlace, Patch, Stage, StageEditor (+9 more)

### Community 179 - "ClipAction"
Cohesion: 0.11
Nodes (18): audio_segment(), ClipAction, ApplyGrid, Copy, Cut, Delete, Duplicate, EditScene (+10 more)

### Community 180 - "src/tracking.rs"
Cohesion: 0.16
Nodes (6): all_cells(), DEFAULT_HEIGHT, half(), Show, Tracker, white()

### Community 182 - "ScenePropsView"
Cohesion: 0.28
Nodes (5): ScenePropsView, Tab, Effects, Properties, Third

### Community 183 - "scene_props.rs"
Cohesion: 0.10
Nodes (26): Catalog, apply_to_others(), BAR_H, bar_slider(), block_props(), child(), chip(), FX_EXT (+18 more)

### Community 184 - "Chase"
Cohesion: 0.38
Nodes (3): Chase, chase_starts_follows_and_stops(), show_with_timeline()

### Community 185 - "props.rs"
Cohesion: 0.09
Nodes (23): text_field(), Segmented, DialogKind, ImportEv2, ImportModel, LoadTexture, LoadVenue, SaveVenue (+15 more)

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
Nodes (8): FxPreview, apply_effect(), apply_effect_hold(), feature_levels(), luma(), to_rgb(), write_colors(), Effect

### Community 190 - "SceneKind"
Cohesion: 0.33
Nodes (4): SceneKind, Fx, Static, Super

### Community 191 - "TriggerBand"
Cohesion: 0.25
Nodes (5): TriggerBand, .ALL, High, Low, Mid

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
Cohesion: 0.33
Nodes (5): Example: Rekordbox with TimecodeLink, OSC input, OSC, tempo and timecode, Tempo, Timecode

### Community 200 - "toolbar.rs"
Cohesion: 0.08
Nodes (22): begin(), context(), dropdown(), ICON_SLOT, item(), ITEM_H, MenuItem, MIN_W (+14 more)

### Community 201 - "Capability"
Cohesion: 0.17
Nodes (8): add_range_until_every_value_is_used(), cap_for_kind(), Capability, last_matching(), normalize_repairs_gaps(), ProfileChannel, ranges(), ranges_always_cover_0_to_255()

### Community 202 - "Dialog<'a>"
Cohesion: 0.13
Nodes (5): Dialog<'a>, Kind, Cancel, Primary, Secondary

### Community 203 - "Touch surface"
Cohesion: 0.40
Nodes (4): Adding elements, Editing, Operating, Touch surface

### Community 204 - "Drag"
Cohesion: 0.29
Nodes (7): Drag, FadeIn, FadeOut, Lead, Left, Move, Right

### Community 205 - "drag.rs"
Cohesion: 0.46
Nodes (3): drag_number(), endless_delta(), raw_available()

### Community 206 - "build-local-artifacts"
Cohesion: 0.22
Nodes (9): container, if, name, needs, runs-on, strategy, build-local-artifacts, fail-fast (+1 more)

### Community 207 - "MatchRule"
Cohesion: 0.50
Nodes (4): MatchRule, Address, Name, NameRemapped

### Community 212 - "Cmd"
Cohesion: 0.29
Nodes (7): Cmd, Color, Press, Track, TrackToggle, Value, Xy

### Community 223 - "Grip"
Cohesion: 0.40
Nodes (5): Grip, Body, Corner, EdgeX, EdgeY

### Community 225 - "color_picker.rs"
Cohesion: 0.14
Nodes (16): CANVAS_COLORS, canvas_swatches(), color_picker(), color_swatches(), hsv_color(), HUE_H, parse_hex(), PRESET_COLORS (+8 more)

### Community 230 - "views/sound.rs"
Cohesion: 0.17
Nodes (19): AUDIO_EXT, audio_files(), BAR_H, clock(), crossfade_bar(), deck_color(), DECK_H, deck_name() (+11 more)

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

### Community 249 - "FontId"
Cohesion: 0.17
Nodes (3): Doc<'a>, FontId, caption()

### Community 257 - "with"
Cohesion: 0.29
Nodes (7): with, merge-multiple, name, path, pattern, persist-credentials, submodules

### Community 272 - "measure.rs"
Cohesion: 0.14
Nodes (10): End, Measure, snap_points(), SNAP_PX, Handles, object_box(), paint_box(), project() (+2 more)

### Community 276 - "mcp/src/profiles.rs"
Cohesion: 0.09
Nodes (14): AppProfiles, DEFAULT_PORT, MemoryProfiles, ProfileStore, create_list_update_delete(), delete(), format(), get() (+6 more)

### Community 340 - "Layer"
Cohesion: 0.11
Nodes (14): ProgrammerMode, Blind, Edit, Live, items_mode(), mode_switch(), Layer, Live (+6 more)

### Community 348 - "AppState"
Cohesion: 0.12
Nodes (23): color(), Mapper, combo(), hint(), LIST_H, MAP_EXT, MapFile, palette_button() (+15 more)

## Knowledge Gaps
- **701 isolated node(s):** `Update`, `Loading`, `Loading`, `Failed`, `OpenShow` (+696 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1749 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **22 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Show` connect `Show` to `SoundPlayer`, `library_panel.rs`, `import.rs`, `core/src/venue.rs`, `fx.rs`, `app/src/obs.rs`, `.ui`, `target_shape`, `control/tracking.rs`, `ChannelRef`, `ShowError`, `measure.rs`, `Control`, `MoveFx`, `.effects_tab`, `rig.rs`, `tests.rs`, `ChannelValue`, `ofl/src/lib.rs`, `missing_audio.rs`, `views/touch.rs`, `core/src/lib.rs`, `View`, `FixtureAction`, `scene_grid.rs`, `Snapshot`, `.end_frame`, `ChannelRef`, `replace.rs`, `DmxCraftApp`, `tools.rs`, `stage_editor.rs`, `replace/tests.rs`, `remote/mod.rs`, `TouchLayout`, `src/tracking.rs`, `sync/mod.rs`, `scene_props.rs`, `replace_dialog.rs`, `Effect`, `Timeline`, `plan_replace`, `stage_canvas.rs`, `feature.rs`, `TouchView`, `app.rs`, `motion.rs`, `engine.rs`, `viz/mod.rs`, `theme.rs`, `autosave.rs`, `AppState`, `timecode.rs`, `scene_import.rs`, `call`, `AppState`, `runtime.rs`, `show.rs`, `layout.rs`, `patch_grid.rs`, `Placement`, `GroupMember`, `BankScope`, `duration`, `snap.rs`, `patch_export.rs`, `Object`?**
  _High betweenness centrality (0.106) - this node is a cross-community bridge._
- **Are the 227 inferred relationships involving `t()` (e.g. with `.apply_menu()` and `.autosave_tick()`) actually correct?**
  _`t()` has 227 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Update`, `Loading`, `Loading` to the rest of the system?**
  _701 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `SoundPlayer` be split into smaller, more focused modules?**
  _Cohesion score 0.12380952380952381 - nodes in this community are weakly interconnected._
- **Why does `t()` connect `t` to `library_panel.rs`, `programmer.rs`, `ViewCtx`, `i18n/mod.rs`, `outline.rs`, `.ui`, `target_shape`, `Theme`, `control/tracking.rs`, `viz/library.rs`, `measure.rs`, `titlebar.rs`, `.effects_tab`, `updater.rs`, `app/src/profiles.rs`, `fx_ui.rs`, `plain`, `audio_trigger_ui.rs`, `missing_audio.rs`, `views/touch.rs`, `View`, `FixtureAction`, `scene_grid.rs`, `DmxCraftApp`, `settings_window.rs`, `stage_editor.rs`, `ScenePropsView`, `scene_props.rs`, `props.rs`, `replace_dialog.rs`, `stage.rs`, `dialog.rs`, `control/timeline.rs`, `fader.rs`, `toolbar.rs`, `TouchView`, `app.rs`, `viz/mod.rs`, `AppState`, `scene_import.rs`, `Layer`, `advanced.rs`, `paint_clip`, `AppState`, `textures.rs`, `color_picker.rs`, `views/sound.rs`, `layout.rs`, `patch_grid.rs`, `snap.rs`, `Designed`, `patch_export.rs`, `file_dialog.rs`, `TouchKind`, `Quality`, `Settings`?**
  _High betweenness centrality (0.102) - this node is a cross-community bridge._
- **Should `library_panel.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.08668076109936575 - nodes in this community are weakly interconnected._
- **Why does `Engine` connect `ChannelRef` to `library_panel.rs`, `global.rs`, `programmer.rs`, `ViewCtx`, `app/src/obs.rs`, `mcp/src/venue.rs`, `.ui`, `target_shape`, `Theme`, `control/tracking.rs`, `Clip`, `Host`, `mcp/src/profiles.rs`, `rig.rs`, `tests.rs`, `audio_trigger_ui.rs`, `views/touch.rs`, `core/src/lib.rs`, `crash.rs`, `t`, `View`, `mcp.rs`, `FixtureAction`, `scene_grid.rs`, `Snapshot`, `.end_frame`, `ChannelRef`, `replace.rs`, `DmxCraftApp`, `settings_window.rs`, `tools.rs`, `remote/mod.rs`, `sync/mod.rs`, `scene_props.rs`, `Chase`, `replace_dialog.rs`, `stage.rs`, `control/timeline.rs`, `.feedback`, `app/src/audio.rs`, `Show`, `app.rs`, `engine.rs`, `AppState`, `timecode.rs`, `scene_import.rs`, `Layer`, `Shuffle`, `advanced.rs`, `call`, `AppState`, `runtime.rs`, `audio_triggers.rs`, `show.rs`, `paint_item`, `duration`, `Sync`?**
  _High betweenness centrality (0.097) - this node is a cross-community bridge._