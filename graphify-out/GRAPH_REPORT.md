# Graph Report - DmxCraft  (2026-12-23)

## Corpus Check
- 226 files · ~464,384 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 22 file(s) not represented in the graph (top: (none) 5, .ttf 4, .ico 2)

## Summary
- 6550 nodes · 17058 edges · 274 communities (249 shown, 25 thin omitted)
- Extraction: 96% EXTRACTED · 4% INFERRED · 0% AMBIGUOUS · INFERRED: 757 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `e0c83508`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- SoundPlayer
- app.rs
- patch_grid.rs
- import.rs
- stream_deck/render.rs
- programmer.rs
- tools.rs
- steps
- fx.rs
- replace_dialog.rs
- palettes.rs
- ChannelRef
- Control
- viz/library.rs
- jobs
- with
- vm116.rs
- OBS integration
- ViewCtx
- MenuAction
- autosave.rs
- window.rs
- Icon
- core/src/audio.rs
- rig.rs
- steps
- host
- tests.rs
- core/src/venue.rs
- Note
- ofl/src/lib.rs
- missing_audio.rs
- timeline/tests.rs
- dmxcraft
- runtime.rs
- t
- housing.rs
- DMXCraft – UI guidelines
- system_fonts.rs
- FixtureAction
- scene_grid.rs
- replace.rs
- Control
- DmxFrame
- viz/render.rs
- DMXCraft – notes for AI assistants
- DmxCraftApp
- Settings
- replace/tests.rs
- i18n/mod.rs
- remote/mod.rs
- src/touch.rs
- send_frame
- changelog.rs
- sync/mod.rs
- src/heads.rs
- props.rs
- network.rs
- DmxOutput
- stage.rs
- Knob<'a>
- scene_import.rs
- Scene
- control/timeline.rs
- plan_replace
- steps
- deck.rs
- stage_canvas.rs
- app/src/audio.rs
- Show
- feature.rs
- titlebar.rs
- Deserialize
- motion.rs
- Obs
- viz/mod.rs
- theme.rs
- SoundBoard
- fx/mapping.rs
- timecode.rs
- profile_builder/heads.rs
- Shuffle
- .ui
- assist.rs
- ShutterEffect
- devices.rs
- profile.rs
- fx_color.rs
- Toggle<'a>
- app.js
- Sync
- ChannelKind
- textures.rs
- CapabilityKind
- pdf.rs
- udmx.rs
- model.rs
- audio_triggers.rs
- qxf.rs
- status.rs
- layout.rs
- file.rs
- paint_item
- stream_deck/tests.rs
- app.rs
- Placement
- widgets/wheel.rs
- Theme
- Changelog
- duration
- snap.rs
- Designed
- patch_export.rs
- ProgrammerMode
- Object
- core/src/lib.rs
- BankScope
- osc.rs
- convert.rs
- feedback.rs
- StreamDecks
- mcp.rs
- output/src/lib.rs
- wheels.rs
- plan
- streamdeck/tests.rs
- Command
- AudioGrid
- super
- CurveShape
- views/sound.rs
- ui_tests.rs
- audio_trigger_ui.rs
- blocks.rs
- RoomMap
- mcp/src/venue.rs
- media.rs
- fx_ui.rs
- session
- enttec_pro.rs
- FontId
- ChannelValue
- Clip
- MapPreset
- .paint
- Function
- app/src/profiles.rs
- menu.rs
- DeckSlot
- stream_deck/look.rs
- VizView
- updater.rs
- room_plan.rs
- crash.rs
- Model
- file_dialog.rs
- FxHasher
- varispeed.rs
- .row
- app/src/obs.rs
- wheels_tests.rs
- ev2.rs
- Problem
- server.rs
- mcp.rs
- Calibrate
- blocks_tests.rs
- Snapshot
- global.rs
- DeckState
- midi.rs
- README.md
- tools.rs
- Arrange
- ClipAction
- AppState
- .show
- ProgrammerMode
- scene_props.rs
- discord.rs
- object_box
- Keyboard and MIDI mapping
- AI assistant (MCP)
- 3D visualizer
- src/tracking.rs
- text_field
- PlanShape
- AudioPlayer
- Value
- SOUND tab
- super
- env
- OSC, tempo and timecode
- Mapper
- de.rs
- .update
- Tab
- Dialog<'a>
- Touch surface
- Discord status
- gltf_import.rs
- build-local-artifacts
- ButtonStyle
- OrbitCamera
- fader.rs
- Stream Deck
- ofl-bundle.rs
- hid.rs
- Event
- measure.rs
- plain
- UpdateBadge
- GroupMember
- .show
- src/wheel.rs
- MenuItem<'a>
- lock.rs
- Mounting
- Deserialize
- show.rs
- TitleInfo
- Protocol
- send
- FooterButton<'a>
- Fader
- ok
- look.rs
- announce
- ColorPreset
- plan.rs
- drag.rs
- release.ps1
- Shape
- desktop.rs
- bridge.rs
- pointer
- video_out.rs
- release-install.md
- ProfileChannel
- .show_items
- v1.7.0 - 2026-11-30
- TouchKind
- Driver
- Quality
- arc
- Transform
- Chase
- SceneKind
- ChaserPreset
- SettingsCx
- TriggerBand
- with
- v1.8.0 - 2026-12-09
- StageCanvas
- Grip
- Swatch
- Show
- Write
- ObsSettings
- label_tokens
- Target
- DeckTarget
- .is_empty
- Box<dyn serialport::SerialPort>
- key_of
- mcp/src/profiles.rs
- ViewCtx

## God Nodes (most connected - your core abstractions)
1. `Ui` - 365 edges
2. `Engine` - 320 edges
3. `t()` - 307 edges
4. `Show` - 275 edges
5. `AppState` - 165 edges
6. `Icon` - 125 edges
7. `ViewCtx` - 118 edges
8. `Timeline` - 102 edges
9. `FixtureType` - 97 edges
10. `ChannelKind` - 94 edges

## Surprising Connections (you probably didn't know these)
- `delete()` --calls--> `t()`  [INFERRED]
  crates/app/src/titlebar.rs → crates/app/src/i18n/mod.rs
- `modifier()` --calls--> `t()`  [INFERRED]
  crates/app/src/titlebar.rs → crates/app/src/i18n/mod.rs
- `angle_label()` --calls--> `t()`  [INFERRED]
  crates/app/src/viz/snap.rs → crates/app/src/i18n/mod.rs
- `grid_label()` --calls--> `t()`  [INFERRED]
  crates/app/src/viz/snap.rs → crates/app/src/i18n/mod.rs
- `lamp()` --calls--> `full()`  [INFERRED]
  crates/app/src/ui/theme.rs → crates/core/src/fx/feature.rs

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

## Communities (274 total, 25 thin omitted)

### Community 0 - "SoundPlayer"
Cohesion: 0.12
Nodes (3): SoundPlayer, SoundBoard, TouchImage

### Community 1 - "app.rs"
Cohesion: 0.10
Nodes (21): UserProfile, LibraryDrag, BuilderRequest, Edit, New, Open, Template, template() (+13 more)

### Community 2 - "patch_grid.rs"
Cohesion: 0.11
Nodes (10): View, body(), caption(), FixtureSettings, hanging_of(), range_row(), SetupView, StageEditorView (+2 more)

### Community 3 - "import.rs"
Cohesion: 0.10
Nodes (40): address_wins_over_name_and_every_fixture_is_used_once(), by_name(), cv(), empty(), FixtureLink, FixtureMatch, FixtureMatchEntry, HEAD (+32 more)

### Community 4 - "stream_deck/render.rs"
Cohesion: 0.11
Nodes (12): arrange(), ATLAS_W, cut_out(), cut_out_skips_the_row_padding(), Done, GAP, IMAGE_PX, images_are_arranged_without_overlap() (+4 more)

### Community 5 - "programmer.rs"
Cohesion: 0.10
Nodes (39): FADER_W, Category, All, Beam, Color, Dimmer, Gobo, .ITEMS (+31 more)

### Community 6 - "tools.rs"
Cohesion: 0.11
Nodes (33): any_obj(), boolean(), build_steps(), camera_schema(), channel_kind(), clip_schema(), collect_values(), existing_fixtures() (+25 more)

### Community 7 - "steps"
Cohesion: 0.09
Nodes (22): env, CARGO_TERM_COLOR, jobs, test, os, name, on, pull_request (+14 more)

### Community 8 - "fx.rs"
Cohesion: 0.16
Nodes (30): all_presets_render_every_beam(), apply(), apply_effect_hold(), Beam, beams(), burst_width_widens_rings(), color_span(), ColorFx (+22 more)

### Community 9 - "replace_dialog.rs"
Cohesion: 0.11
Nodes (17): dialog_keeps_its_size_and_replaces(), dim(), error_text(), function_row(), FUNCTION_W, locked_closes_the_dialog(), MAX_MOVES, Open (+9 more)

### Community 10 - "palettes.rs"
Cohesion: 0.29
Nodes (8): builtin(), load_user(), named(), NamedPalette, path(), save_user(), palette_editor(), PaletteStore

### Community 12 - "Control"
Cohesion: 0.06
Nodes (34): add_find_and_json(), ButtonMode, Toggle, Value, channels_key(), Control, AudioFade, AudioMaster (+26 more)

### Community 13 - "viz/library.rs"
Cohesion: 0.12
Nodes (16): BLACK, Builder, builtin(), builtins_insert_with_fresh_ids(), DARK, EXT, GREY, load_user() (+8 more)

### Community 14 - "jobs"
Cohesion: 0.17
Nodes (11): needs, runs-on, jobs, build-global-artifacts, name, on, pull_request, push (+3 more)

### Community 15 - "with"
Cohesion: 0.40
Nodes (11): steps, steps, steps, steps, steps, id, if, name (+3 more)

### Community 16 - "vm116.rs"
Cohesion: 0.09
Nodes (27): all_zero_frame_is_compressed(), COMPRESSED_SLOTS, DATA_SLOTS, devices(), encode_frame(), full_frame_uses_data_reports(), key_of(), KEY_PREFIX (+19 more)

### Community 17 - "OBS integration"
Cohesion: 0.25
Nodes (7): Browser source, OBS actions, OBS integration, Setup, Sound of videos, Tips, Video blocks

### Community 18 - "ViewCtx"
Cohesion: 0.05
Nodes (40): form(), fold_section(), section_header(), time_field_compact(), editor(), tool_sep(), VizView, apply_placement() (+32 more)

### Community 19 - "MenuAction"
Cohesion: 0.07
Nodes (27): MenuAction, About, AudioFade, AudioMute, CheckUpdates, DmxLevels, ExportPatchList, ImportScenes (+19 more)

### Community 20 - "autosave.rs"
Cohesion: 0.16
Nodes (8): AutoSave, autosave_only_when_due_dirty_and_saved_before(), now_secs(), off(), RECOVERY_EVERY, RecoveryInfo, without_folder_nothing_pending(), grid()

### Community 21 - "window.rs"
Cohesion: 0.11
Nodes (22): color(), Overlay, channel_label(), combo(), hint(), LIST_H, MAP_EXT, MapFile (+14 more)

### Community 22 - "Icon"
Cohesion: 0.02
Nodes (86): Icon, AlignH, AlignV, ArrangeGrid, ArrangeRow, ArrowsH, Builder, Camera (+78 more)

### Community 23 - "core/src/audio.rs"
Cohesion: 0.08
Nodes (40): analyze(), Analyzer, bands_separate_kick_and_hats(), bassline_and_intro_keep_the_grid(), Biquad, BPM_MAX, BPM_MIN, detect_grid() (+32 more)

### Community 24 - "rig.rs"
Cohesion: 0.07
Nodes (43): fill(), panels_keep_their_size_when_the_window_is_minimized(), sizes(), SMALLEST, Steady, area(), Desk, fixtures_lie_where_they_hang() (+35 more)

### Community 25 - "steps"
Cohesion: 0.08
Nodes (24): env, runs-on, steps, timeout-minutes, GH_TOKEN, TAG, tag, jobs (+16 more)

### Community 26 - "host"
Cohesion: 0.29
Nodes (7): env, if, needs, outputs, runs-on, host, val

### Community 27 - "tests.rs"
Cohesion: 0.07
Nodes (57): a_pulsing_dimmer_effect_does_not_pull_the_position_down(), blending_does_not_depend_on_the_order_of_values(), blind_keeps_output_but_monitor_shows_edits(), color_fx_drives_rgb_and_moves(), crossfade_is_a_morph(), cv(), defaults_are_rendered(), dimmer_effects_dim_rgb_only_fixtures_lit_by_another_scene() (+49 more)

### Community 28 - "core/src/venue.rs"
Cohesion: 0.11
Nodes (12): aiming_a_moving_head_inverts_its_direction(), Environment, hang_below_nearest_truss(), IDENTITY, Material, moving_head_aim(), moving_head_direction(), rotation() (+4 more)

### Community 29 - "Note"
Cohesion: 0.05
Nodes (41): Note, .ALL, AmberFolded, AnglesClamped, AnglesKept, BrightnessToDimmer, CellsDropped, CellsRepeated (+33 more)

### Community 30 - "ofl/src/lib.rs"
Cohesion: 0.09
Nodes (21): dedupe_keys(), git(), main(), qxf_files(), run(), OflError, Invalid, Json (+13 more)

### Community 31 - "missing_audio.rs"
Cohesion: 0.21
Nodes (12): AUDIO_EXT, CHECK_EVERY, file_name(), finds_missing_and_relinks_keeping_cut(), folder_search_matches_file_names(), index_folder(), missing_id(), MissingAudio (+4 more)

### Community 32 - "timeline/tests.rs"
Cohesion: 0.20
Nodes (14): a_video_next_to_music_gets_its_own_tracks(), a_video_without_playable_sound_says_so(), blocks_and_the_play_position_snap_to_markers(), context_menus_add_rename_and_delete_markers(), double_click_renames_marker_and_track_with_the_whole_name_selected(), dragging_moves_a_marker_past_another_and_keeps_which_is_which(), keys_jump_between_markers_and_clicks_select_them(), live_mode_can_jump_but_not_edit() (+6 more)

### Community 33 - "dmxcraft"
Cohesion: 0.80
Nodes (5): dmxcraft, dmxcraft-core, dmxcraft-mcp, dmxcraft-ofl, dmxcraft-output

### Community 34 - "runtime.rs"
Cohesion: 0.14
Nodes (12): engine_keeps_running_without_device(), Failing, output_keeps_running_after_a_panic_elsewhere(), OutputStatus, Connecting, Error, Running, Stopped (+4 more)

### Community 36 - "t"
Cohesion: 0.05
Nodes (63): moved_out(), programmer_rail(), t(), kind_color(), capability_fields(), card_row(), category_label(), check() (+55 more)

### Community 37 - "housing.rs"
Cohesion: 0.13
Nodes (19): a_name_given_by_the_user_does_not_turn_a_par_into_a_bar(), cells(), dimensions(), every_library_fixture_has_a_sensible_size(), housings_have_their_real_size(), Kind, Bar, Blinder (+11 more)

### Community 38 - "DMXCraft – UI guidelines"
Cohesion: 0.20
Nodes (9): 1. Principles, 2. Design tokens (`ui/theme.rs`), 3. Layout, 4. Components (`ui/widgets/`), 5. Interaction, 6. Text & icons, 7. UI architecture, 8. Checks before every commit (+1 more)

### Community 39 - "system_fonts.rs"
Cohesion: 0.13
Nodes (3): Emoji, install(), SystemFonts

### Community 40 - "FixtureAction"
Cohesion: 0.07
Nodes (26): FixtureAction, AddToGroup, Copy, CopyLayout, Cut, Delete, Duplicate, InvertOrder (+18 more)

### Community 41 - "scene_grid.rs"
Cohesion: 0.07
Nodes (52): programmer_values(), Action, Bank, Compact, CreateSuper, Delete, DuplicateScene, Flash (+44 more)

### Community 42 - "replace.rs"
Cohesion: 0.10
Nodes (33): ChannelDef, nearest_slot(), apply_replace(), apply_to_engine(), axis_range(), ChannelRow, context(), count_controls() (+25 more)

### Community 43 - "Control"
Cohesion: 0.09
Nodes (50): alt_click(), bank_step_wraps(), button(), button_rect(), channel_mapping_sets_live_value(), channel_name(), describe(), describe_mapping() (+42 more)

### Community 44 - "DmxFrame"
Cohesion: 0.12
Nodes (4): addresses_are_one_based(), DmxFrame, UNIVERSE_SIZE, Engine

### Community 45 - "viz/render.rs"
Cohesion: 0.06
Nodes (39): cone(), cube(), cylinder(), Mesh, meshes_are_valid(), plane(), truss(), tube() (+31 more)

### Community 46 - "DMXCraft – notes for AI assistants"
Cohesion: 0.40
Nodes (4): DMXCraft – notes for AI assistants, Orientation (save tokens), Rules, Structure

### Community 47 - "DmxCraftApp"
Cohesion: 0.15
Nodes (3): DmxCraftApp, fill_types(), repair_window_size()

### Community 48 - "Settings"
Cohesion: 0.13
Nodes (8): cable_belongs_to_one_universe(), DECK_BRIGHTNESS, default_instance_name(), hidden_tabs_from_old_setting(), last_tab_stays(), RECENT_MAX, Settings, StreamDeckSettings

### Community 49 - "replace/tests.rs"
Cohesion: 0.19
Nodes (35): a_type_the_show_already_uses_is_not_overwritten(), cells_map_one_to_one(), cmy(), cmy_flags_and_mixed_colors(), color_wheel_to_rgb_and_back(), details_list_every_channel(), drgb(), effect_scenes_open_the_new_dimmer() (+27 more)

### Community 50 - "i18n/mod.rs"
Cohesion: 0.13
Nodes (9): all_texts_translated(), DE, Lang, .ALL, De, En, tr!, set_lang() (+1 more)

### Community 51 - "remote/mod.rs"
Cohesion: 0.05
Nodes (50): addresses(), APP_JS, apply(), CLIENT_TIMEOUT, Cmd, Color, Press, Track (+42 more)

### Community 52 - "src/touch.rs"
Cohesion: 0.16
Nodes (10): deck_page_holds_one_element_per_key(), deck_pages_load_and_deleted_pages_leave_no_target(), images_are_pruned_and_old_integer_positions_load(), items_find_free_spots(), json_roundtrip_and_cleanup(), LONG_PRESS_MS, pages_can_be_reordered(), prune_keeps_on_images_and_old_items_load() (+2 more)

### Community 53 - "send_frame"
Cohesion: 0.13
Nodes (15): BREAK, DMX_BAUD, DmxLine, frame_is_break_mark_startcode_and_512_channels(), frame_over_pseudo_terminal(), FRAME_TIME, FTDI_VENDOR_ID, list_serial_devices() (+7 more)

### Community 54 - "changelog.rs"
Cohesion: 0.05
Nodes (44): browser(), EMBEDDED, every_known_group_has_its_own_mark_and_color(), Group, group_title(), installed(), Kind, Added (+36 more)

### Community 55 - "sync/mod.rs"
Cohesion: 0.12
Nodes (16): FeedbackConfig, Config, DEFAULT_OSC_PORT, find_scene(), Info, LINK_PEER_TIMEOUT, Listener, osc_commands_drive_the_engine() (+8 more)

### Community 57 - "src/heads.rs"
Cohesion: 0.10
Nodes (27): a_layout_without_heads_turns_recognition_off(), bar(), ch(), channels_of_the_fixture_are_set_on_their_head(), detect_heads(), FixtureType, grid_grows_for_all_heads(), HEAD_KEY (+19 more)

### Community 58 - "props.rs"
Cohesion: 0.13
Nodes (8): renumber(), duplicate_object(), fixture_folders_are_exclusive(), FixtureFolder, mul(), Object, room_and_tree(), Venue

### Community 59 - "network.rs"
Cohesion: 0.10
Nodes (25): ARTNET_KEY, SACN_KEY, artnet_arrives_at_the_destination(), ARTNET_BROADCAST, artnet_destination(), ARTNET_LEN, artnet_packet(), artnet_packet_layout() (+17 more)

### Community 60 - "DmxOutput"
Cohesion: 0.13
Nodes (6): NullOutput, RecordingOutput, DmxOutput, OutputError, NotFound, Transfer

### Community 61 - "stage.rs"
Cohesion: 0.09
Nodes (32): select_all(), click_selection(), copy_look(), fx_button(), GroupAction, AddSelection, Delete, New (+24 more)

### Community 63 - "scene_import.rs"
Cohesion: 0.14
Nodes (21): bank_row(), body(), DETAILS_H, INDENT, labels(), list(), MARK, Off (+13 more)

### Community 65 - "Scene"
Cohesion: 0.08
Nodes (27): Scene, audio_grid_sets_tempo_and_offset(), ClipContent, Audio, Group, Obs, Scene, Video (+19 more)

### Community 66 - "control/timeline.rs"
Cohesion: 0.06
Nodes (37): audio_marks(), AUDIO_TRACK_H, DEFAULT_CLIP_MS, Drag, FadeIn, FadeOut, Lead, Left (+29 more)

### Community 67 - "plan_replace"
Cohesion: 0.21
Nodes (7): K, Layout<'a>, MIX, NAMED, SAME, to_u8(), Tx<'a>

### Community 68 - "steps"
Cohesion: 0.10
Nodes (19): jobs, msi, runs-on, steps, name, on, push, workflow_dispatch (+11 more)

### Community 69 - "deck.rs"
Cohesion: 0.10
Nodes (21): Decks, DIAL_FINE, DIAL_STEP, first_page(), fitting(), go_to(), Held, held_for() (+13 more)

### Community 70 - "stage_canvas.rs"
Cohesion: 0.15
Nodes (18): AMBER, Camera, fit(), fixture_pos(), fixture_rect(), live_colors(), paint_effects(), paint_fixture() (+10 more)

### Community 71 - "app/src/audio.rs"
Cohesion: 0.11
Nodes (19): a_slow_scene_does_not_make_the_music_jump(), analysis(), analyze_file(), cache_file(), DECLICK, decoder(), duration_ms(), has_sound() (+11 more)

### Community 72 - "Show"
Cohesion: 0.11
Nodes (12): grid_axes(), Show, .VIRTUAL_DIMMER, Fixture, Group, PatchError, BadUniverse, OutOfRange (+4 more)

### Community 73 - "feature.rs"
Cohesion: 0.16
Nodes (14): apply_levels(), block(), chaser_levels(), ChaserFx, curve_levels(), curve_phasing_shifts_beams(), CurveFx, custom_value() (+6 more)

### Community 74 - "titlebar.rs"
Cohesion: 0.18
Nodes (21): clip(), delete(), HEIGHT, k(), levels(), lock(), main_menu(), modifier() (+13 more)

### Community 75 - "Deserialize"
Cohesion: 0.11
Nodes (9): default_feedback(), APC_MK2_PALETTE, DeviceModel, .ALL, ApcMiniMk2, Generic, matching_output(), MidiDevice (+1 more)

### Community 76 - "motion.rs"
Cohesion: 0.06
Nodes (37): a_line_uses_the_whole_field(), along(), apply(), catmull(), circle_goes_round(), dist(), EaseScope, Cycle (+29 more)

### Community 77 - "Obs"
Cohesion: 0.23
Nodes (3): connects_and_plays_video_block(), Obs, VideoPlay

### Community 78 - "viz/mod.rs"
Cohesion: 0.12
Nodes (26): take(), AXIS_COLORS, deg_quat(), euler_matches_core_rotation(), GizmoDrag, hit_y(), model_tex_id(), move_all() (+18 more)

### Community 79 - "theme.rs"
Cohesion: 0.05
Nodes (77): accent(), accent_dim(), accent_hover(), Active, apply(), BAND_HIGH, BAND_LOW, BAND_MID (+69 more)

### Community 80 - "SoundBoard"
Cohesion: 0.09
Nodes (15): Deck, DECKS, default_board_is_not_saved_and_old_shows_load(), file_name(), MIN_WIDTH, Pad, pad_grid_keeps_used_pads(), PAD_GRID_MAX (+7 more)

### Community 81 - "fx/mapping.rs"
Cohesion: 0.14
Nodes (12): paint_mapping(), dragging_a_side_leaves_the_opposite_one(), every_preset_gives_colors(), glyph(), local_inside_and_outside(), MappingFx, mix(), smooth() (+4 more)

### Community 82 - "timecode.rs"
Cohesion: 0.11
Nodes (18): midi_timecode(), add_frames(), ARTNET_PORT, artnet_timecode(), CHASE_TOLERANCE_MS, Clock, clock_freewheels_and_holds(), DROPOUT (+10 more)

### Community 83 - "profile_builder/heads.rs"
Cohesion: 0.16
Nodes (12): add_head(), current(), distributed(), fit(), grid(), MAX_SIDE, super::ProfileBuilder, blocks_are_found_between_master_channels() (+4 more)

### Community 84 - "Shuffle"
Cohesion: 0.13
Nodes (5): Engine, PlayingScene, Random, Rng, Shuffle

### Community 85 - ".ui"
Cohesion: 0.08
Nodes (13): FLAG_W, MARKER_H, marker_label(), marker_lane_h(), MarkerUi, PASSED_MS, RENAME_W, TimelineView (+5 more)

### Community 86 - "assist.rs"
Cohesion: 0.16
Nodes (10): apply_camera(), camera_json(), camera_views_and_values(), find_point(), quality(), quality_key(), VizView, decode_texture() (+2 more)

### Community 87 - "ShutterEffect"
Cohesion: 0.09
Nodes (19): ShutterEffect, .ALL, Burst, Closed, Lightning, Open, Pulse, RampDown (+11 more)

### Community 88 - "devices.rs"
Cohesion: 0.13
Nodes (10): DeviceOutput, health_with(), list_devices(), missing_devices_are_reported_not_fatal(), network_outputs_are_always_listed(), NetworkConfig, open_without_assignment_fails_clearly(), run_worker() (+2 more)

### Community 89 - "profile.rs"
Cohesion: 0.07
Nodes (23): beam_angle_order_gives_the_zoom_direction(), CATEGORIES, DMX_CONNECTORS, entity(), entity_text(), fine_names(), fixture_types_detect_kinds_and_keep_keys(), heads_of_a_mode_reach_the_fixture_type() (+15 more)

### Community 90 - "fx_color.rs"
Cohesion: 0.14
Nodes (13): button(), drag_step(), drag_value(), LABEL_W, paint_strip(), parse_value(), row_after(), ROW_H (+5 more)

### Community 92 - "app.js"
Cohesion: 0.06
Nodes (82): alpha(), api(), applyTheme(), askPin(), buildTabs(), clamp(), colorOf(), contain() (+74 more)

### Community 93 - "Sync"
Cohesion: 0.14
Nodes (11): artnet_timecode_arrives_over_udp(), listen(), ListenStatus, Error, Listening, Off, lock(), osc_arrives_over_udp() (+3 more)

### Community 94 - "ChannelKind"
Cohesion: 0.06
Nodes (27): FxPreview, ChannelKind, .ALL, Amber, Blue, ColorWheel, Control, Dimmer (+19 more)

### Community 95 - "textures.rs"
Cohesion: 0.13
Nodes (26): asphalt(), brick(), builtin(), builtins_are_seamless_and_decode(), carpet(), checker(), cobblestone(), concrete() (+18 more)

### Community 96 - "CapabilityKind"
Cohesion: 0.06
Nodes (32): cap_for_kind(), Capability, CapabilityKind, .ALL, ColorIntensity, ColorPreset, ColorTemperature, Effect (+24 more)

### Community 97 - "pdf.rs"
Cohesion: 0.12
Nodes (6): A4, deflate(), Font, MISSING, SYSTEM_INFO, write_font()

### Community 98 - "udmx.rs"
Cohesion: 0.13
Nodes (16): CMD_SET_CHANNEL_RANGE, devices(), find(), FRAME, is_udmx(), key_of(), KEY_PREFIX, list() (+8 more)

### Community 99 - "model.rs"
Cohesion: 0.09
Nodes (8): load_file(), B64, b64_decode(), b64_encode(), Model, ModelPart, part_roundtrip_through_json(), Texture

### Community 100 - "audio_triggers.rs"
Cohesion: 0.14
Nodes (11): compute(), env_key(), EnvState, Failed, Loading, Ready, fire(), is_fader() (+3 more)

### Community 101 - "qxf.rs"
Cohesion: 0.22
Nodes (11): channel_def(), child(), convert_qxf(), converts_modes_and_kinds(), kind_from_group(), kind_from_preset(), qlc_physical(), qlc_ranges() (+3 more)

### Community 102 - "status.rs"
Cohesion: 0.18
Nodes (15): dot_color(), dot_shows_the_worst_state(), Link, LinkState, Idle, Ok, Problem, load_color() (+7 more)

### Community 103 - "layout.rs"
Cohesion: 0.14
Nodes (20): ACCENT, both_variants_render_as_pdf_with_several_pages(), builtin_font(), bundled_fonts_have_the_needed_characters(), fit_widths(), INK, MUTED, NOTO_SEMIBOLD (+12 more)

### Community 104 - "file.rs"
Cohesion: 0.18
Nodes (11): boxed(), descriptor(), MAX_STSD, mp4(), other_and_damaged_files_are_read_as_they_are(), PREDEFINED_MP4, read(), sound_descriptions() (+3 more)

### Community 105 - "paint_item"
Cohesion: 0.19
Nodes (20): height_bar_only_with_a_target_and_room(), content_rect(), current_target(), current_target_id(), fader_parts(), field_pos(), H_VALUE_W, height_travel() (+12 more)

### Community 106 - "stream_deck/tests.rs"
Cohesion: 0.16
Nodes (15): button(), draw_keys(), every_key_and_strip_part_gets_a_picture(), fired(), key_triggers_like_a_touch_button(), lock_blocks_presses_but_not_releases(), long_press_waits(), looks_change_with_the_state_only() (+7 more)

### Community 107 - "app.rs"
Cohesion: 0.12
Nodes (12): block_input(), Changes, Installed, Update, edit_preview(), load_step(), LockDialog, OUTPUT_HZ (+4 more)

### Community 108 - "Placement"
Cohesion: 0.23
Nodes (13): angles(), Calibration, CalPoint, finds_position_and_rotation_from_four_marks(), fit(), Head, norm(), placement_of() (+5 more)

### Community 109 - "widgets/wheel.rs"
Cohesion: 0.21
Nodes (6): HANDLE, label(), LABEL_H, SectionFader, SlotTile, VALUE_H

### Community 110 - "Theme"
Cohesion: 0.03
Nodes (69): palette_button(), color32(), Theme, .ALL, Contrast, Daylight, Ember, Midnight (+61 more)

### Community 111 - "Changelog"
Cohesion: 0.12
Nodes (15): Added, Added, Added, Added, Changed, Changed, Changelog, Fixed (+7 more)

### Community 112 - "duration"
Cohesion: 0.16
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

### Community 116 - "ProgrammerMode"
Cohesion: 0.13
Nodes (3): lerp(), PlayingScene, ChannelRef

### Community 117 - "Object"
Cohesion: 0.23
Nodes (8): axes(), Face, FaceDrag, faces(), hit(), MIN_LEN, paint(), SIZE

### Community 118 - "core/src/lib.rs"
Cohesion: 0.06
Nodes (17): FadeState, In, Out, MAX_STEP_ADVANCES_PER_TICK, PAN_DEG_PER_S, RELEASE_DARK_MS, RELEASE_LIGHT_MS, SceneProgress (+9 more)

### Community 119 - "BankScope"
Cohesion: 0.05
Nodes (28): apply_effect(), BankScope, All, Bank, Banks, Off, OutsideBank, duplicate_zone_copies_scenes_behind_original() (+20 more)

### Community 120 - "osc.rs"
Cohesion: 0.22
Nodes (15): cmd(), decode(), decode_into(), decodes_messages_and_bundles(), encode(), message(), OscArg, Bool (+7 more)

### Community 121 - "convert.rs"
Cohesion: 0.14
Nodes (26): angle_range(), capabilities(), channel_kind(), convert_fixture(), default_value(), degrees(), fine_aliases(), Lookup (+18 more)

### Community 122 - "feedback.rs"
Cohesion: 0.13
Nodes (20): decoded(), diff(), FeedbackStatus, BadTarget, Error, NoTarget, Off, Sending (+12 more)

### Community 123 - "StreamDecks"
Cohesion: 0.11
Nodes (22): close_all(), DeckInfo, DeckState, Connected, Error, Found, device_thread(), Entry (+14 more)

### Community 124 - "mcp.rs"
Cohesion: 0.13
Nodes (13): bridge_command(), installed_bridge(), McpLink, McpStatus, Error, Off, Running, VizJob (+5 more)

### Community 125 - "output/src/lib.rs"
Cohesion: 0.13
Nodes (5): OutputConfig, OutputKind, .ALL, Devices, Simulation

### Community 126 - "wheels.rs"
Cohesion: 0.08
Nodes (26): range_label(), range_title(), block(), color_of(), GAP, grid(), HEAD_H, release_menu() (+18 more)

### Community 127 - "plan"
Cohesion: 0.29
Nodes (7): plan, publishing, tag, tag-flag, env, outputs, runs-on

### Community 128 - "streamdeck/tests.rs"
Cohesion: 0.15
Nodes (12): encode_image(), corner(), device_loop_sends_the_newest_image_and_reports_the_loss(), dials_and_swipes(), Fake, images_are_turned_for_the_panel(), input_reports_become_events(), key_image_is_split_into_reports() (+4 more)

### Community 129 - "Command"
Cohesion: 0.15
Nodes (14): Command, Bank, BankStep, Blackout, Master, Refresh, SceneFlash, SceneGo (+6 more)

### Community 130 - "AudioGrid"
Cohesion: 0.19
Nodes (5): audio_segment(), AudioAnalysis, AudioGrid, AudioSegment, grid_helpers()

### Community 131 - "super"
Cohesion: 0.24
Nodes (4): glyph(), LIBRARY, paint(), ICON_FAMILY

### Community 132 - "CurveShape"
Cohesion: 0.14
Nodes (13): CurveShape, .ALL, Custom, InverseRamp, Pulse, Ramp, Random, Sine (+5 more)

### Community 133 - "views/sound.rs"
Cohesion: 0.11
Nodes (24): AUDIO_EXT, audio_files(), BAR_H, clock(), crossfade_bar(), deck_color(), DECK_H, deck_name() (+16 more)

### Community 134 - "ui_tests.rs"
Cohesion: 0.27
Nodes (8): Desk, dial_follows_the_mouse(), find(), keys_trigger_when_not_editing(), page_is_added_filled_and_arranged(), page_is_offered_in_the_web_remote_by_a_switch(), page_key_changes_the_page_shown(), SIZE

### Community 135 - "audio_trigger_ui.rs"
Cohesion: 0.21
Nodes (10): apply_trigger_pick(), trigger_cx(), trigger_ui(), TriggerAction, CancelPick, None, Pick, TriggerCx (+2 more)

### Community 136 - "blocks.rs"
Cohesion: 0.24
Nodes (8): toggle(), choice(), mixed_row(), multi_block_props(), prepare_props(), selected_blocks(), set_all(), Shared

### Community 137 - "RoomMap"
Cohesion: 0.21
Nodes (3): edge_on(), RoomMap, surfaces_seen_from_the_edge_are_lines()

### Community 138 - "mcp/src/venue.rs"
Cohesion: 0.43
Nodes (11): add_object(), add_truss_and_hang_fixture(), apply_object(), delete_objects(), get_venue(), num(), object_json(), place_fixtures() (+3 more)

### Community 139 - "media.rs"
Cohesion: 0.06
Nodes (35): Catalog, add_block_menu(), AddBlock, Audio, Obs, ObsSettings, Video, default_media_track() (+27 more)

### Community 140 - "fx_ui.rs"
Cohesion: 0.16
Nodes (24): Id, color_fx_ui(), edit_colors(), label_row(), slider_row(), toggle_row(), BodyCtx, combo() (+16 more)

### Community 141 - "session"
Cohesion: 0.22
Nodes (9): run(), session(), Shared, Status, Connected, Connecting, Failed, Off (+1 more)

### Community 142 - "enttec_pro.rs"
Cohesion: 0.15
Nodes (11): END, FRAME, KEY_PREFIX, LABEL_SEND_DMX, message(), message_layout(), MESSAGE_LEN, RETRY (+3 more)

### Community 143 - "FontId"
Cohesion: 0.17
Nodes (4): Doc<'a>, font_name(), FontId, caption()

### Community 144 - "ChannelValue"
Cohesion: 0.24
Nodes (8): cv(), demo_is_valid(), demo_show(), empty_show(), ensure_builtin_types(), ChannelValue, big_show(), large_show_renders_within_a_tick()

### Community 145 - "Clip"
Cohesion: 0.11
Nodes (16): paint_bands(), paint_beats(), paint_clip(), paint_segments(), paint_triggers(), Clip, FadeCurve, .ALL (+8 more)

### Community 146 - "MapPreset"
Cohesion: 0.09
Nodes (22): default_palette(), MapPreset, .ALL, Bounce, Burst, Butterfly, Explosion, Fire (+14 more)

### Community 148 - "Function"
Cohesion: 0.14
Nodes (13): Function, .ALL, Cells, Color, Focus, Fog, Gobo, Intensity (+5 more)

### Community 149 - "app/src/profiles.rs"
Cohesion: 0.26
Nodes (9): delete(), file(), load_all(), load_user(), save(), sort(), sort_user(), today() (+1 more)

### Community 150 - "menu.rs"
Cohesion: 0.13
Nodes (11): begin(), context(), dropdown(), ICON_SLOT, item(), ITEM_H, MenuItem, MIN_W (+3 more)

### Community 151 - "DeckSlot"
Cohesion: 0.21
Nodes (5): Item, DeckSlot, Dial, Key, TouchPage

### Community 152 - "stream_deck/look.rs"
Cohesion: 0.23
Nodes (7): fitted(), KeyLook, paint_dial(), paint_key(), paint_page_name(), rgb(), icons_only()

### Community 153 - "VizView"
Cohesion: 0.09
Nodes (16): DialogKind, ImportEv2, ImportModel, LoadTexture, LoadVenue, SaveVenue, Mode, Build (+8 more)

### Community 154 - "updater.rs"
Cohesion: 0.08
Nodes (29): APP_NAME, client(), github_latest(), install_kind(), installed_by_msi(), InstallKind, Browser, Msi (+21 more)

### Community 155 - "room_plan.rs"
Cohesion: 0.24
Nodes (8): BOX, Places, WORLD, available(), FIXTURE_M, place(), RoomPlan, ZOOM

### Community 156 - "crash.rs"
Cohesion: 0.18
Nodes (11): arm(), Armed, civil(), emergency_save(), install(), log_file(), marker_file(), MAX_LOG (+3 more)

### Community 157 - "Model"
Cohesion: 0.13
Nodes (20): brightness_report(), changes(), chunks(), feature(), hidapi::HidDevice, Inputs, key_reports(), list() (+12 more)

### Community 158 - "file_dialog.rs"
Cohesion: 0.19
Nodes (6): Pending, Purpose, ImportScenes, OpenShow, SaveShowAs, SHOW_EXT

### Community 160 - "varispeed.rs"
Cohesion: 0.12
Nodes (11): a_tone_stays_a_clean_tone(), changing_the_speed_makes_no_jump(), Control, cubic(), ends_and_starts_later(), HZ, normal_speed_changes_nothing(), position_is_the_place_in_the_file_at_any_speed() (+3 more)

### Community 161 - ".row"
Cohesion: 0.22
Nodes (14): DragObjects, Tree, TreeAction, Delete, Drop, Duplicate, GroupSelection, NewFolder (+6 more)

### Community 162 - "app/src/obs.rs"
Cohesion: 0.18
Nodes (11): auth_matches_obs_websocket_example(), auth_response(), b64(), browser_mode_creates_the_browser_source_and_serves_the_page(), DRIFT_MS, engine(), fake_obs(), PRELOAD_MS (+3 more)

### Community 163 - "wheels_tests.rs"
Cohesion: 0.26
Nodes (7): a_section_fader_stays_within_its_section(), a_tile_sets_the_wheel_and_unused_ranges_are_left_out(), alt_click_makes_a_touch_button_in_the_color(), Desk, different_types_get_their_own_buttons(), sections_with_the_same_name_are_numbered(), spot()

### Community 164 - "ev2.rs"
Cohesion: 0.19
Nodes (12): Missing, argb(), DEFAULT_TRUSS_LEN, Ev2Fixture, Ev2Import, import(), imports_geometry_and_fixtures(), node() (+4 more)

### Community 165 - "Problem"
Cohesion: 0.15
Nodes (19): problem_text(), Problem, DuplicateChannel, DuplicateInMode, DuplicateMode, EmptyChannelName, EmptyMode, EmptyModeName (+11 more)

### Community 166 - "server.rs"
Cohesion: 0.19
Nodes (7): bridge_forwards_to_server(), header(), http_roundtrip(), McpServer, origin_ok(), post(), serve()

### Community 167 - "mcp.rs"
Cohesion: 0.26
Nodes (11): Host, call_tool(), error(), handle(), handle_one(), host(), initialize(), initialize_and_list() (+3 more)

### Community 169 - "blocks_tests.rs"
Cohesion: 0.33
Nodes (6): layer_goes_to_all_even_if_the_first_already_has_it(), light_settings_leave_media_blocks_alone(), mixed_switch_turns_all_on_first(), Panel, prepare_and_its_channels_for_all(), scenes()

### Community 170 - "Snapshot"
Cohesion: 0.29
Nodes (6): following_is_no_undo_step(), History, LIMIT, live_values_are_undoable(), Snapshot, undo_redo_roundtrip()

### Community 171 - "global.rs"
Cohesion: 0.25
Nodes (14): apply(), button(), fader(), hidden_tracking_follow_works(), Input, Press, Value, programmer() (+6 more)

### Community 172 - "DeckState"
Cohesion: 0.25
Nodes (7): DeckState, Empty, Ended, Fading, Paused, Playing, Ready

### Community 173 - "midi.rs"
Cohesion: 0.11
Nodes (11): MidiEvent, MidiHub, parse(), parses_note_and_cc(), Input, Key, Midi, MidiMessage (+3 more)

### Community 174 - "README.md"
Cohesion: 0.22
Nodes (7): Build from source, DMX interfaces, Documentation, Features, Install, License, Screenshots

### Community 176 - "tools.rs"
Cohesion: 0.20
Nodes (29): add_clips(), add_effect(), add_fixtures(), apply_clip_fields(), apply_scene_fields(), base64(), call(), changed_scene() (+21 more)

### Community 177 - "Arrange"
Cohesion: 0.33
Nodes (6): Arrange, AlignH, AlignV, Grid, Reset, Row

### Community 179 - "ClipAction"
Cohesion: 0.12
Nodes (17): ClipAction, ApplyGrid, Copy, Cut, Delete, Duplicate, EditScene, Grid (+9 more)

### Community 180 - "AppState"
Cohesion: 0.08
Nodes (15): AppState, Focus, Bank, Effect, Scenes, Timeline, Mode, Builder (+7 more)

### Community 181 - ".show"
Cohesion: 0.19
Nodes (27): ai(), audio(), AUTOSAVE_MINUTES, customize(), discord(), feedback_status(), full_combo(), general() (+19 more)

### Community 182 - "ProgrammerMode"
Cohesion: 0.11
Nodes (12): ProgrammerMode, Blind, Edit, Live, Layer, Live, Programmer, Quick (+4 more)

### Community 183 - "scene_props.rs"
Cohesion: 0.05
Nodes (46): ControlViews, advanced(), banks_of(), pick_tile(), Picker, picker_window(), PickTarget, Jump (+38 more)

### Community 184 - "discord.rs"
Cohesion: 0.11
Nodes (18): Activity, APPLICATION_ID, Discord, FRAME_MAX, long_text_is_cut(), MIN_GAP, OP_CLOSE, OP_FRAME (+10 more)

### Community 185 - "object_box"
Cohesion: 0.24
Nodes (7): floor_plan(), FloorShape, Handles, object_box(), paint_box(), seg_dist(), shape_mesh()

### Community 186 - "Keyboard and MIDI mapping"
Cohesion: 0.29
Nodes (6): Keyboard and MIDI mapping, Making new elements mappable, Mappable elements, Setting up MIDI controllers (Settings → MIDI), Turning mapping on, Window

### Community 187 - "AI assistant (MCP)"
Cohesion: 0.29
Nodes (6): AI assistant (MCP), Connecting, Security, Structure, Tools, Turning it on

### Community 188 - "3D visualizer"
Cohesion: 0.29
Nodes (6): 3D visualizer, Camera points, Import from Easy View 2, Next steps, Technology, Venue

### Community 189 - "src/tracking.rs"
Cohesion: 0.24
Nodes (5): all_cells(), DEFAULT_HEIGHT, half(), MIN_TOP_HEIGHT, white()

### Community 190 - "text_field"
Cohesion: 0.06
Nodes (29): body(), CANVAS_COLORS, canvas_swatches(), color_picker(), color_swatches(), hsv_color(), HUE_H, parse_hex() (+21 more)

### Community 191 - "PlanShape"
Cohesion: 0.20
Nodes (8): PlanShape, .ALL, BarHorizontal, BarVertical, Effect, Matrix, Round, Square

### Community 192 - "AudioPlayer"
Cohesion: 0.13
Nodes (8): AudioPlayer, fader_pickup_after_reset(), has_audio(), mute_and_fade(), WaveState, Failed, Loading, Ready

### Community 193 - "Value"
Cohesion: 0.36
Nodes (7): handshake_and_activity(), Link<S>, read_frame(), read_reply(), ready(), refusals_are_errors(), write_frame()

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

### Community 198 - "Mapper"
Cohesion: 0.19
Nodes (7): fires_id(), fixed_target(), is_value_control(), Mapper, overlay_id(), pick_id(), Sent

### Community 200 - ".update"
Cohesion: 0.29
Nodes (8): fire(), media_action(), media_settings(), names(), open(), read_json(), seek(), send_json()

### Community 201 - "Tab"
Cohesion: 0.12
Nodes (16): SettingsWindow, sidebar(), Tab, Ai, .ALL, Audio, Customize, Discord (+8 more)

### Community 202 - "Dialog<'a>"
Cohesion: 0.12
Nodes (7): Button, Dialog, Dialog<'a>, Kind, Cancel, Primary, Secondary

### Community 203 - "Touch surface"
Cohesion: 0.50
Nodes (4): Adding elements, Editing, Operating, Touch surface

### Community 204 - "Discord status"
Cohesion: 0.50
Nodes (3): Discord status, For developers, Requirements

### Community 205 - "gltf_import.rs"
Cohesion: 0.17
Nodes (8): linear_to_srgb(), load(), loads_base_color_texture(), loads_embedded_triangle_with_node_transform(), MAX_TRIANGLES, percent_decode(), RawPart, smooth_normals()

### Community 206 - "build-local-artifacts"
Cohesion: 0.22
Nodes (9): container, if, name, needs, runs-on, strategy, build-local-artifacts, fail-fast (+1 more)

### Community 207 - "ButtonStyle"
Cohesion: 0.25
Nodes (8): ButtonStyle, .ALL, Image, Led, Normal, Outline, Round, Switch

### Community 208 - "OrbitCamera"
Cohesion: 0.24
Nodes (3): OrbitCamera, overview_shows_the_plan_unmirrored(), ray_through_center_hits_target()

### Community 209 - "fader.rs"
Cohesion: 0.15
Nodes (14): DOT_H, FaderEvent, Changed, None, Release, ToggleFx, fine_mark(), HANDLE (+6 more)

### Community 210 - "Stream Deck"
Cohesion: 0.22
Nodes (9): Devices, Dials, For developers, Good to know, Look of the keys, Pages, Setting up, Stream Deck (+1 more)

### Community 211 - "ofl-bundle.rs"
Cohesion: 0.47
Nodes (3): git(), main(), run()

### Community 212 - "hid.rs"
Cohesion: 0.43
Nodes (3): HID, lock(), with()

### Community 213 - "Event"
Cohesion: 0.22
Nodes (8): Event, Connected, DialPress, DialTurn, Gone, Key, Sensor, Swipe

### Community 214 - "measure.rs"
Cohesion: 0.24
Nodes (5): End, Measure, snap_points(), SNAP_PX, project()

### Community 215 - "plain"
Cohesion: 0.38
Nodes (8): cells(), Column, columns(), plain(), Style, Table, PatchRow, Doc

### Community 216 - "UpdateBadge"
Cohesion: 0.29
Nodes (7): UpdateBadge, Available, Busy, Error, Installed, InstallerStarted, None

### Community 217 - "GroupMember"
Cohesion: 0.22
Nodes (4): GroupMember, members_length(), SceneGroup, Show

### Community 218 - ".show"
Cohesion: 0.33
Nodes (5): Desk, dialog_selects_imports_and_is_one_undo_step(), find(), finish(), SceneImport

### Community 219 - "src/wheel.rs"
Cohesion: 0.16
Nodes (9): ChannelRange, finds_the_same_position_on_another_wheel(), MIN_RAINBOW, MIN_SWEEP, RangeUse, Slot, Sweep, Unused (+1 more)

### Community 221 - "lock.rs"
Cohesion: 0.31
Nodes (7): digest(), hash_and_verify(), hash_password(), hex(), MASTER, unlocks(), verify()

### Community 222 - "Mounting"
Cohesion: 0.40
Nodes (5): Mounting, Half, Left, Swapped, Upright

### Community 223 - "Deserialize"
Cohesion: 0.27
Nodes (7): bx(), find_box(), mp4_duration_ms(), reads_mp4_length(), VideoOutput, Browser, Media

### Community 224 - "show.rs"
Cohesion: 0.10
Nodes (26): address_map_marks_ranges(), aim_moving_head_respects_limits(), FixtureLimits, groups_follow_fixture_removal(), json_roundtrip(), LEGACY_UNIVERSES, id_type!, MAX_UNIVERSES (+18 more)

### Community 225 - "TitleInfo"
Cohesion: 0.20
Nodes (9): audio_control(), AudioInfo, AudioMaster, Mapping, ShowTab, missing_alert(), show(), TitleInfo (+1 more)

### Community 226 - "Protocol"
Cohesion: 0.50
Nodes (4): Protocol, Main, Mini, Original

### Community 227 - "send"
Cohesion: 0.22
Nodes (9): Link, open_pipe(), send(), Status, Connected, Connecting, Error, NotRunning (+1 more)

### Community 229 - "Fader"
Cohesion: 0.21
Nodes (3): Fader, FaderRange, fader_ranges()

### Community 230 - "ok"
Cohesion: 0.33
Nodes (11): failed_add_effect_leaves_scene_unchanged(), failed_super_scene_leaves_nothing(), full_workflow(), helpful_errors(), host(), import_scenes_from_a_file(), obs_action_clips(), ok() (+3 more)

### Community 231 - "look.rs"
Cohesion: 0.14
Nodes (21): Physics, color_wheel_gets_nearest_slot(), is_color(), Look, LookPart, All, Color, Intensity (+13 more)

### Community 232 - "announce"
Cohesion: 0.25
Nodes (9): env, if, needs, runs-on, env, env, BUILD_MANIFEST_NAME, GH_TOKEN (+1 more)

### Community 233 - "ColorPreset"
Cohesion: 0.17
Nodes (10): ColorPreset, .ALL, Burst, KnightRider, Perlin, Plasma, Rainbow, RandomFill (+2 more)

### Community 234 - "plan.rs"
Cohesion: 0.27
Nodes (7): clamp(), default_position(), grid(), grid_fits_inside(), MARGIN, row(), row_is_evenly_spread()

### Community 235 - "drag.rs"
Cohesion: 0.46
Nodes (3): drag_number(), endless_delta(), raw_available()

### Community 236 - "release.ps1"
Cohesion: 0.60
Nodes (3): Fail(), Run(), Undo()

### Community 237 - "Shape"
Cohesion: 0.20
Nodes (10): Shape, Box, Cylinder, Group, Model, Plane, Truss, TrussProfile (+2 more)

### Community 239 - "bridge.rs"
Cohesion: 0.36
Nodes (5): dechunk(), error_for(), forward(), not_running_gives_error_with_id(), run()

### Community 240 - "pointer"
Cohesion: 0.67
Nodes (3): hovering(), os_cursor(), pointer()

### Community 241 - "video_out.rs"
Cohesion: 0.12
Nodes (18): CHUNK, DEFAULT_PORT, get(), header(), host_ok(), lock(), media_id(), mime() (+10 more)

### Community 243 - "ProfileChannel"
Cohesion: 0.32
Nodes (5): add_range_until_every_value_is_used(), normalize_repairs_gaps(), ProfileChannel, ranges(), ranges_always_cover_0_to_255()

### Community 245 - "v1.7.0 - 2026-11-30"
Cohesion: 0.50
Nodes (4): Added, Changed, Fixed, v1.7.0 - 2026-11-30

### Community 246 - "TouchKind"
Cohesion: 0.20
Nodes (8): TouchKind, Button, Color, Fader, Knob, Label, Tracking, Xy

### Community 247 - "Driver"
Cohesion: 0.20
Nodes (7): Driver, ArtNet, EnttecPro, OpenDmx, Sacn, Udmx, Vm116

### Community 248 - "Quality"
Cohesion: 0.25
Nodes (6): Quality, .ALL, High, Low, Medium, Ultra

### Community 249 - "arc"
Cohesion: 0.25
Nodes (3): ICON_PNG, texture(), window_icon()

### Community 250 - "Transform"
Cohesion: 0.25
Nodes (7): Transform, .ALL, Center, HorizontalSymmetry, None, Reverse, VerticalSymmetry

### Community 251 - "Chase"
Cohesion: 0.38
Nodes (3): Chase, chase_starts_follows_and_stops(), show_with_timeline()

### Community 252 - "SceneKind"
Cohesion: 0.33
Nodes (4): SceneKind, Fx, Static, Super

### Community 253 - "ChaserPreset"
Cohesion: 0.25
Nodes (7): ChaserPreset, .ALL, Fill, Inward, Outward, Random, Single

### Community 254 - "SettingsCx"
Cohesion: 0.50
Nodes (3): SettingsCx, DeckStatus, DmxDevice

### Community 256 - "TriggerBand"
Cohesion: 0.25
Nodes (5): TriggerBand, .ALL, High, Low, Mid

### Community 257 - "with"
Cohesion: 0.29
Nodes (7): with, merge-multiple, name, path, pattern, persist-credentials, submodules

### Community 258 - "v1.8.0 - 2026-12-09"
Cohesion: 0.50
Nodes (4): Added, Changed, Fixed, v1.8.0 - 2026-12-09

### Community 259 - "StageCanvas"
Cohesion: 0.29
Nodes (4): CanvasMode, Edit, Select, StageCanvas

### Community 260 - "Grip"
Cohesion: 0.40
Nodes (5): Grip, Body, Corner, EdgeX, EdgeY

### Community 261 - "Swatch"
Cohesion: 0.50
Nodes (4): Swatch, Auto, Color, Custom

### Community 265 - "label_tokens"
Cohesion: 0.60
Nodes (5): label_with_glyphs(), label_tokens(), LabelPart, Icon, Text

### Community 266 - "Target"
Cohesion: 0.40
Nodes (5): Target, Channel, Converted, Dropped, VirtualDimmer

### Community 267 - "DeckTarget"
Cohesion: 0.50
Nodes (4): DeckTarget, Next, Page, Previous

### Community 276 - "mcp/src/profiles.rs"
Cohesion: 0.14
Nodes (12): AppProfiles, DEFAULT_PORT, MemoryProfiles, ProfileStore, create_list_update_delete(), delete(), format(), get() (+4 more)

### Community 348 - "ViewCtx"
Cohesion: 0.04
Nodes (69): grid_of(), shows_page(), ViewCtx, pad_look_rows(), add_page(), add_tile(), COLORS, add_deck_page() (+61 more)

## Knowledge Gaps
- **765 isolated node(s):** `Update`, `Loading`, `Loading`, `Failed`, `Added` (+760 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1978 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **25 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Show` connect `Show` to `SoundPlayer`, `app.rs`, `patch_grid.rs`, `StageCanvas`, `import.rs`, `programmer.rs`, `tools.rs`, `fx.rs`, `RoomMap`, `replace_dialog.rs`, `media.rs`, `ChannelRef`, `Control`, `ObsSettings`, `ChannelValue`, `autosave.rs`, `window.rs`, `stream_deck/look.rs`, `rig.rs`, `room_plan.rs`, `tests.rs`, `ofl/src/lib.rs`, `missing_audio.rs`, `timeline/tests.rs`, `app/src/obs.rs`, `wheels_tests.rs`, `runtime.rs`, `housing.rs`, `scene_grid.rs`, `Snapshot`, `Control`, `replace.rs`, `DmxCraftApp`, `tools.rs`, `replace/tests.rs`, `remote/mod.rs`, `AppState`, `src/touch.rs`, `sync/mod.rs`, `scene_props.rs`, `object_box`, `src/heads.rs`, `props.rs`, `src/tracking.rs`, `text_field`, `scene_import.rs`, `Scene`, `Mapper`, `stage_canvas.rs`, `feature.rs`, `motion.rs`, `viz/mod.rs`, `theme.rs`, `OrbitCamera`, `timecode.rs`, `measure.rs`, `assist.rs`, `GroupMember`, `.show`, `ViewCtx`, `show.rs`, `layout.rs`, `paint_item`, `stream_deck/tests.rs`, `app.rs`, `Placement`, `Theme`, `snap.rs`, `patch_export.rs`, `ProgrammerMode`, `Object`, `core/src/lib.rs`, `BankScope`?**
  _High betweenness centrality (0.104) - this node is a cross-community bridge._
- **Are the 254 inferred relationships involving `t()` (e.g. with `.apply_menu()` and `.autosave_tick()`) actually correct?**
  _`t()` has 254 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Update`, `Loading`, `Loading` to the rest of the system?**
  _765 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `SoundPlayer` be split into smaller, more focused modules?**
  _Cohesion score 0.11522048364153627 - nodes in this community are weakly interconnected._
- **Why does `Engine` connect `ChannelRef` to `app.rs`, `patch_grid.rs`, `programmer.rs`, `ui_tests.rs`, `audio_trigger_ui.rs`, `tools.rs`, `RoomMap`, `replace_dialog.rs`, `mcp/src/venue.rs`, `ChannelValue`, `ViewCtx`, `mcp/src/profiles.rs`, `window.rs`, `rig.rs`, `tests.rs`, `crash.rs`, `timeline/tests.rs`, `app/src/obs.rs`, `wheels_tests.rs`, `t`, `runtime.rs`, `mcp.rs`, `Calibrate`, `scene_grid.rs`, `Snapshot`, `global.rs`, `Control`, `DmxFrame`, `replace.rs`, `DmxCraftApp`, `tools.rs`, `remote/mod.rs`, `.show`, `ProgrammerMode`, `sync/mod.rs`, `scene_props.rs`, `src/heads.rs`, `stage.rs`, `text_field`, `scene_import.rs`, `AudioPlayer`, `control/timeline.rs`, `deck.rs`, `Mapper`, `app/src/audio.rs`, `.update`, `Show`, `Obs`, `timecode.rs`, `Shuffle`, `.ui`, `.show`, `ViewCtx`, `Sync`, `show.rs`, `wheels.rs`, `audio_triggers.rs`, `paint_item`, `stream_deck/tests.rs`, `app.rs`, `Theme`, `ProgrammerMode`, `core/src/lib.rs`, `feedback.rs`, `Chase`, `mcp.rs`, `SettingsCx`?**
  _High betweenness centrality (0.100) - this node is a cross-community bridge._
- **Should `app.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.10384068278805121 - nodes in this community are weakly interconnected._
- **Why does `t()` connect `t` to `app.rs`, `patch_grid.rs`, `programmer.rs`, `views/sound.rs`, `audio_trigger_ui.rs`, `blocks.rs`, `RoomMap`, `palettes.rs`, `media.rs`, `fx_ui.rs`, `replace_dialog.rs`, `viz/library.rs`, `ViewCtx`, `window.rs`, `app/src/profiles.rs`, `file_dialog.rs`, `missing_audio.rs`, `.row`, `Calibrate`, `scene_grid.rs`, `Control`, `DmxCraftApp`, `Settings`, `i18n/mod.rs`, `.show`, `changelog.rs`, `scene_props.rs`, `discord.rs`, `stage.rs`, `text_field`, `scene_import.rs`, `control/timeline.rs`, `titlebar.rs`, `viz/mod.rs`, `fader.rs`, `profile_builder/heads.rs`, `.ui`, `measure.rs`, `plain`, `.show`, `fx_color.rs`, `ViewCtx`, `textures.rs`, `TitleInfo`, `model.rs`, `status.rs`, `layout.rs`, `app.rs`, `Theme`, `snap.rs`, `Designed`, `patch_export.rs`, `Quality`, `wheels.rs`?**
  _High betweenness centrality (0.081) - this node is a cross-community bridge._