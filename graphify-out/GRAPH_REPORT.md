# Graph Report - DmxCraft  (2026-12-22)

## Corpus Check
- 220 files · ~454,320 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 22 file(s) not represented in the graph (top: (none) 5, .ttf 4, .ico 2)

## Summary
- 6381 nodes · 16630 edges · 267 communities (245 shown, 22 thin omitted)
- Extraction: 96% EXTRACTED · 4% INFERRED · 0% AMBIGUOUS · INFERRED: 741 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `4b440989`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- SoundPlayer
- library_panel.rs
- discord.rs
- import.rs
- stream_deck/render.rs
- programmer.rs
- SoundBoard
- steps
- fx.rs
- replace_dialog.rs
- mapping/mod.rs
- ChannelRef
- dialog.rs
- viz/library.rs
- jobs
- with
- vm116.rs
- OBS integration
- Timeline
- MenuAction
- Control
- changelog.rs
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
- autosave.rs
- dmxcraft
- ChannelDef
- t
- updater.rs
- DMXCraft – UI guidelines
- system_fonts.rs
- FixtureAction
- scene_grid.rs
- replace.rs
- .end_frame
- deck.rs
- Gpu
- DMXCraft – notes for AI assistants
- DmxCraftApp
- settings_window.rs
- replace/tests.rs
- menu.rs
- remote/mod.rs
- src/touch.rs
- send_frame
- time_field.rs
- sync/mod.rs
- src/heads.rs
- Venue
- network.rs
- DmxOutput
- stage.rs
- Knob<'a>
- Sync
- Timeline
- control/timeline.rs
- plan_replace
- steps
- stream_deck.rs
- stage_canvas.rs
- app/src/audio.rs
- Show
- feature.rs
- titlebar.rs
- core/src/venue.rs
- motion.rs
- fx/mapping.rs
- viz/mod.rs
- theme.rs
- ChannelRef
- call
- timecode.rs
- scene_import.rs
- Shuffle
- text_field
- OrbitCamera
- ShutterEffect
- devices.rs
- profile.rs
- engine.rs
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
- status.rs
- layout.rs
- egui
- paint_item
- stream_deck/tests.rs
- ProfileBuilder
- Placement
- GroupMember
- BankScope
- Changelog
- duration
- snap.rs
- Designed
- patch_export.rs
- ProgrammerMode
- Object
- dialog.rs
- Scene
- osc.rs
- convert.rs
- feedback.rs
- streamdeck.rs
- mcp.rs
- OutputKind
- model.rs
- plan
- streamdeck/tests.rs
- Command
- global.rs
- super
- CurveShape
- Profile
- MoveFx
- Ui
- i18n/mod.rs
- mcp/src/venue.rs
- media.rs
- Theme
- gltf_import.rs
- enttec_pro.rs
- Kind
- window.rs
- Clip
- Serialize
- send
- Function
- Control
- FontId
- advanced.rs
- AudioPlayer
- assist.rs
- updater.rs
- ok
- src/wheel.rs
- streamdeck.rs
- file_dialog.rs
- FxHasher
- builtin_fixture_types
- .row
- app/src/obs.rs
- wheels.rs
- ev2.rs
- Problem
- server.rs
- mcp.rs
- Calibrate
- wheels_tests.rs
- Snapshot
- StreamDecks
- blocks.rs
- midi.rs
- README.md
- tools.rs
- StageCanvas
- ClipAction
- Mode
- .effects_tab
- .subgroup_bar
- scene_props.rs
- VizView
- app.rs
- Keyboard and MIDI mapping
- AI assistant (MCP)
- 3D visualizer
- ColorPreset
- color_picker.rs
- PlanShape
- AudioGrid
- Transform
- SOUND tab
- super
- env
- OSC, tempo and timecode
- .feedback
- de.rs
- Mesh
- app/src/profiles.rs
- Dialog<'a>
- Touch surface
- Discord status
- MoveShape
- build-local-artifacts
- ButtonStyle
- Fader
- plain
- Stream Deck
- qlc-bundle.rs
- hid.rs
- Event
- Port
- bridge.rs
- UpdateBadge
- Discord
- TouchKind
- DeckInfo
- Grip
- v1.9.0 - 2026-12-21
- Mounting
- props.rs
- show.rs
- AppState
- Protocol
- MenuItem<'a>
- FooterButton<'a>
- Serialize
- views/sound.rs
- look.rs
- announce
- src/tracking.rs
- plan.rs
- drag.rs
- release.ps1
- Easing
- desktop.rs
- DeckState
- pointer
- video_out.rs
- release-install.md
- arc
- label_tokens
- v1.7.0 - 2026-11-30
- super
- FixtureLimits
- Show
- ChaserPreset
- Speed
- palettes.rs
- GroupAction
- Effect
- Drag
- Kind
- with
- block_props
- Arrange
- SceneKind
- Layer
- OflError
- measure.rs
- mcp/src/profiles.rs
- views/touch.rs

## God Nodes (most connected - your core abstractions)
1. `Ui` - 359 edges
2. `Engine` - 318 edges
3. `t()` - 306 edges
4. `Show` - 266 edges
5. `AppState` - 162 edges
6. `Icon` - 125 edges
7. `ViewCtx` - 116 edges
8. `Timeline` - 100 edges
9. `ChannelKind` - 91 edges
10. `FixtureType` - 90 edges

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

## Communities (267 total, 22 thin omitted)

### Community 1 - "library_panel.rs"
Cohesion: 0.12
Nodes (16): LibraryDrag, builtin_types(), drag_ghost(), lib_index(), LibAction, Builder, Delete, LibIndex (+8 more)

### Community 2 - "discord.rs"
Cohesion: 0.14
Nodes (19): APPLICATION_ID, FRAME_MAX, handshake_and_activity(), Link, Link<S>, MIN_GAP, OP_CLOSE, OP_FRAME (+11 more)

### Community 3 - "import.rs"
Cohesion: 0.10
Nodes (42): dot_shows_the_worst_state(), Item, address_wins_over_name_and_every_fixture_is_used_once(), by_name(), cv(), empty(), FixtureLink, FixtureMatch (+34 more)

### Community 4 - "stream_deck/render.rs"
Cohesion: 0.07
Nodes (25): fitted(), KeyLook, paint_dial(), paint_key(), paint_page_name(), rgb(), arrange(), ATLAS_W (+17 more)

### Community 5 - "programmer.rs"
Cohesion: 0.10
Nodes (38): FADER_W, Category, All, Beam, Color, Dimmer, Gobo, .ITEMS (+30 more)

### Community 6 - "SoundBoard"
Cohesion: 0.10
Nodes (13): PadFace, Deck, DECKS, default_board_is_not_saved_and_old_shows_load(), file_name(), MIN_WIDTH, Pad, pad_grid_keeps_used_pads() (+5 more)

### Community 7 - "steps"
Cohesion: 0.09
Nodes (22): env, CARGO_TERM_COLOR, jobs, test, os, name, on, pull_request (+14 more)

### Community 8 - "fx.rs"
Cohesion: 0.18
Nodes (26): all_presets_render_every_beam(), apply(), Beam, beams(), burst_width_widens_rings(), color_span(), ColorFx, fbm() (+18 more)

### Community 9 - "replace_dialog.rs"
Cohesion: 0.05
Nodes (41): layer_goes_to_all_even_if_the_first_already_has_it(), light_settings_leave_media_blocks_alone(), mixed_switch_turns_all_on_first(), Panel, prepare_and_its_channels_for_all(), scenes(), add_menu_with_obs_lists_scenes_and_sources_in_submenus(), add_menu_without_obs_offers_the_settings_instead_of_empty_lists() (+33 more)

### Community 10 - "mapping/mod.rs"
Cohesion: 0.17
Nodes (18): bank_step_wraps(), channel_mapping_sets_live_value(), fire(), fixed_channels_work_without_selection(), group_set(), index_targets(), is_on(), mapping() (+10 more)

### Community 12 - "dialog.rs"
Cohesion: 0.06
Nodes (11): Button, Dialog, FOOTER_H, FooterButton, HEADER_H, INPUT_H, LABEL_W, IconButton (+3 more)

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
Cohesion: 0.09
Nodes (27): all_zero_frame_is_compressed(), COMPRESSED_SLOTS, DATA_SLOTS, devices(), encode_frame(), full_frame_uses_data_reports(), key_of(), KEY_PREFIX (+19 more)

### Community 17 - "OBS integration"
Cohesion: 0.25
Nodes (7): Browser source, OBS actions, OBS integration, Setup, Sound of videos, Tips, Video blocks

### Community 18 - "Timeline"
Cohesion: 0.10
Nodes (12): FLAG_W, MARKER_H, marker_label(), marker_lane_h(), MarkerUi, PASSED_MS, RENAME_W, GridMode (+4 more)

### Community 19 - "MenuAction"
Cohesion: 0.06
Nodes (30): MenuAction, About, AudioFade, AudioMaster, AudioMute, CheckUpdates, DmxLevels, ExportPatchList (+22 more)

### Community 20 - "Control"
Cohesion: 0.09
Nodes (20): add_find_and_json(), ButtonMode, Toggle, Value, Feedback, FeedbackState, Input, Key (+12 more)

### Community 21 - "changelog.rs"
Cohesion: 0.14
Nodes (21): browser(), EMBEDDED, every_known_group_has_its_own_mark_and_color(), Group, group_title(), installed(), parse(), plain() (+13 more)

### Community 22 - "Icon"
Cohesion: 0.02
Nodes (86): Icon, AlignH, AlignV, ArrangeGrid, ArrangeRow, ArrowsH, Builder, Camera (+78 more)

### Community 23 - "core/src/audio.rs"
Cohesion: 0.08
Nodes (40): analyze(), Analyzer, bands_separate_kick_and_hats(), bassline_and_intro_keep_the_grid(), Biquad, BPM_MAX, BPM_MIN, detect_grid() (+32 more)

### Community 24 - "rig.rs"
Cohesion: 0.23
Nodes (19): Beam, bracket(), build(), cell_light(), color_wheel(), cube(), cylinder(), gobo() (+11 more)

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
Cohesion: 0.08
Nodes (39): Id, apply_trigger_pick(), trigger_cx(), trigger_ui(), TriggerAction, CancelPick, None, Pick (+31 more)

### Community 29 - "Note"
Cohesion: 0.05
Nodes (41): Note, .ALL, AmberFolded, AnglesClamped, AnglesKept, BrightnessToDimmer, CellsDropped, CellsRepeated (+33 more)

### Community 30 - "ofl/src/lib.rs"
Cohesion: 0.15
Nodes (12): best_match_finds_easy_view_names(), embedded_library_has_ofl_and_qlc(), embedded_library_loads(), EMBEDDED_OFL, EMBEDDED_QLC, fill_details(), fill_physical(), Library (+4 more)

### Community 31 - "missing_audio.rs"
Cohesion: 0.21
Nodes (12): AUDIO_EXT, CHECK_EVERY, file_name(), finds_missing_and_relinks_keeping_cut(), folder_search_matches_file_names(), index_folder(), missing_id(), MissingAudio (+4 more)

### Community 32 - "autosave.rs"
Cohesion: 0.18
Nodes (7): AutoSave, autosave_only_when_due_dirty_and_saved_before(), now_secs(), off(), RECOVERY_EVERY, RecoveryInfo, without_folder_nothing_pending()

### Community 33 - "dmxcraft"
Cohesion: 0.80
Nodes (5): dmxcraft, dmxcraft-core, dmxcraft-mcp, dmxcraft-ofl, dmxcraft-output

### Community 34 - "ChannelDef"
Cohesion: 0.11
Nodes (14): ChannelDef, ChannelRange, open_value_takes_the_highest_open_range(), RangeEffect, Closed, Color, Gobo, Open (+6 more)

### Community 36 - "t"
Cohesion: 0.06
Nodes (55): fine_mark(), kind_color(), paint_symbol(), capability_fields(), card_row(), category_label(), check(), color_label() (+47 more)

### Community 37 - "updater.rs"
Cohesion: 0.14
Nodes (17): APP_NAME, client(), github_latest(), install_kind(), installed_by_msi(), InstallKind, Browser, Msi (+9 more)

### Community 38 - "DMXCraft – UI guidelines"
Cohesion: 0.20
Nodes (9): 1. Principles, 2. Design tokens (`ui/theme.rs`), 3. Layout, 4. Components (`ui/widgets/`), 5. Interaction, 6. Text & icons, 7. UI architecture, 8. Checks before every commit (+1 more)

### Community 39 - "system_fonts.rs"
Cohesion: 0.13
Nodes (3): Emoji, install(), SystemFonts

### Community 40 - "FixtureAction"
Cohesion: 0.07
Nodes (36): fixture_pos(), apply(), FixtureAction, AddToGroup, Copy, CopyLayout, Cut, Delete (+28 more)

### Community 41 - "scene_grid.rs"
Cohesion: 0.07
Nodes (54): CARD_H, COMPACT_H, programmer_values(), Action, Bank, Compact, CreateSuper, Delete (+46 more)

### Community 42 - "replace.rs"
Cohesion: 0.11
Nodes (29): channels_key(), range_element(), apply_replace(), apply_to_engine(), ChannelRow, Ctx, effect_lights(), for_controls() (+21 more)

### Community 43 - ".end_frame"
Cohesion: 0.13
Nodes (30): alt_click(), button(), button_rect(), fader(), fader_channels(), fires_id(), fixed_target(), in_rotated() (+22 more)

### Community 44 - "deck.rs"
Cohesion: 0.10
Nodes (26): MK2, PLUS, add_page(), add_deck_page(), arrow_keys_stay_on_the_grid(), bank_fills_the_free_keys_once(), BODY_PAD, deck_grid_of() (+18 more)

### Community 45 - "Gpu"
Cohesion: 0.06
Nodes (30): ADDITIVE, Bloom, BLOOM_LEVELS, buffer(), DEPTH, Frame3d, fullscreen_pipeline(), Globals (+22 more)

### Community 46 - "DMXCraft – notes for AI assistants"
Cohesion: 0.40
Nodes (4): DMXCraft – notes for AI assistants, Orientation (save tokens), Rules, Structure

### Community 47 - "DmxCraftApp"
Cohesion: 0.13
Nodes (3): DmxCraftApp, fill_types(), repair_window_size()

### Community 48 - "settings_window.rs"
Cohesion: 0.06
Nodes (55): cable_belongs_to_one_universe(), DECK_BRIGHTNESS, default_instance_name(), hidden_tabs_from_old_setting(), last_tab_stays(), RECENT_MAX, Settings, StreamDeckSettings (+47 more)

### Community 49 - "replace/tests.rs"
Cohesion: 0.21
Nodes (34): a_type_the_show_already_uses_is_not_overwritten(), cells_map_one_to_one(), cmy(), cmy_flags_and_mixed_colors(), color_wheel_to_rgb_and_back(), details_list_every_channel(), drgb(), effect_scenes_open_the_new_dimmer() (+26 more)

### Community 50 - "menu.rs"
Cohesion: 0.13
Nodes (10): begin(), context(), ICON_SLOT, item(), ITEM_H, MenuItem, MIN_W, separator() (+2 more)

### Community 51 - "remote/mod.rs"
Cohesion: 0.05
Nodes (51): addresses(), APP_JS, apply(), CLIENT_TIMEOUT, Cmd, Color, Press, Track (+43 more)

### Community 52 - "src/touch.rs"
Cohesion: 0.11
Nodes (16): deck_page_holds_one_element_per_key(), deck_pages_load_and_deleted_pages_leave_no_target(), DeckSlot, Dial, Key, images_are_pruned_and_old_integer_positions_load(), items_find_free_spots(), json_roundtrip_and_cleanup() (+8 more)

### Community 53 - "send_frame"
Cohesion: 0.10
Nodes (16): Box<dyn serialport::SerialPort>, BREAK, DMX_BAUD, DmxLine, frame_is_break_mark_startcode_and_512_channels(), frame_over_pseudo_terminal(), FRAME_TIME, FTDI_VENDOR_ID (+8 more)

### Community 54 - "time_field.rs"
Cohesion: 0.12
Nodes (17): click_opens_a_number_for_typing(), COMPACT_W, dragging_still_counts_and_opens_nothing(), escape_leaves_the_value_alone(), FINE_STEP_MS, format(), MAX_MS, paint_unit() (+9 more)

### Community 55 - "sync/mod.rs"
Cohesion: 0.12
Nodes (15): FeedbackConfig, Config, DEFAULT_OSC_PORT, find_scene(), Info, LINK_PEER_TIMEOUT, Listener, osc_commands_drive_the_engine() (+7 more)

### Community 57 - "src/heads.rs"
Cohesion: 0.11
Nodes (28): a_layout_without_heads_turns_recognition_off(), bar(), blocks_are_found_between_master_channels(), channels_of_the_fixture_are_set_on_their_head(), detect_heads(), distribute_blocks(), FixtureType, grid_axes() (+20 more)

### Community 58 - "Venue"
Cohesion: 0.15
Nodes (7): load_file(), fixture_folders_are_exclusive(), FixtureFolder, Texture, Object, room_and_tree(), Venue

### Community 59 - "network.rs"
Cohesion: 0.12
Nodes (23): artnet_arrives_at_the_destination(), ARTNET_BROADCAST, artnet_destination(), ARTNET_LEN, artnet_packet(), artnet_packet_layout(), ARTNET_PORT, channels() (+15 more)

### Community 60 - "DmxOutput"
Cohesion: 0.06
Nodes (12): addresses_are_one_based(), DmxFrame, UNIVERSE_SIZE, Engine, NullOutput, RecordingOutput, DmxOutput, OutputConfig (+4 more)

### Community 61 - "stage.rs"
Cohesion: 0.11
Nodes (22): click_selection(), copy_look(), fx_button(), LookAction, Copy, Paste, mapping_handles(), mapping_target() (+14 more)

### Community 63 - "Sync"
Cohesion: 0.15
Nodes (11): artnet_timecode_arrives_over_udp(), listen(), ListenStatus, Error, Listening, Off, lock(), osc_arrives_over_udp() (+3 more)

### Community 65 - "Timeline"
Cohesion: 0.08
Nodes (27): Scene, audio_grid_sets_tempo_and_offset(), ClipContent, Audio, Group, Obs, Scene, Video (+19 more)

### Community 66 - "control/timeline.rs"
Cohesion: 0.07
Nodes (28): audio_marks(), AUDIO_TRACK_H, DEFAULT_CLIP_MS, EDGE, fmt_ms(), HEADER_W, HeaderAction, Delete (+20 more)

### Community 67 - "plan_replace"
Cohesion: 0.17
Nodes (11): K, context(), Layout<'a>, MIX, NAMED, norm(), plan_replace(), rgb_channels() (+3 more)

### Community 68 - "steps"
Cohesion: 0.10
Nodes (19): jobs, msi, runs-on, steps, name, on, push, workflow_dispatch (+11 more)

### Community 69 - "stream_deck.rs"
Cohesion: 0.10
Nodes (18): Decks, DIAL_FINE, DIAL_STEP, first_page(), fitting(), go_to(), grid_of(), Held (+10 more)

### Community 70 - "stage_canvas.rs"
Cohesion: 0.14
Nodes (19): AMBER, BOX, Camera, fit(), fixture_rect(), live_colors(), paint_effects(), paint_fixture() (+11 more)

### Community 71 - "app/src/audio.rs"
Cohesion: 0.13
Nodes (16): analysis(), analyze_file(), cache_file(), DECLICK, duration_ms(), has_sound(), mp3_decoder_can_seek(), open_decoder() (+8 more)

### Community 72 - "Show"
Cohesion: 0.10
Nodes (12): HeadOf, Show, .VIRTUAL_DIMMER, Fixture, Group, PatchError, BadUniverse, OutOfRange (+4 more)

### Community 73 - "feature.rs"
Cohesion: 0.17
Nodes (14): apply_levels(), block(), chaser_levels(), ChaserFx, curve_levels(), curve_phasing_shifts_beams(), CurveFx, custom_value() (+6 more)

### Community 74 - "titlebar.rs"
Cohesion: 0.14
Nodes (23): AudioInfo, clip(), delete(), HEIGHT, k(), levels(), lock(), main_menu() (+15 more)

### Community 75 - "core/src/venue.rs"
Cohesion: 0.11
Nodes (13): aiming_a_moving_head_inverts_its_direction(), Environment, hang_below_nearest_truss(), IDENTITY, Material, moving_head_aim(), moving_head_direction(), mul() (+5 more)

### Community 76 - "motion.rs"
Cohesion: 0.17
Nodes (14): a_line_uses_the_whole_field(), along(), catmull(), dist(), insert_and_remove_points(), lerp(), points_jump(), points_travel_the_closed_path() (+6 more)

### Community 77 - "fx/mapping.rs"
Cohesion: 0.17
Nodes (9): every_preset_gives_colors(), glyph(), local_inside_and_outside(), MappingFx, mix(), smooth(), text_level(), transform() (+1 more)

### Community 78 - "viz/mod.rs"
Cohesion: 0.09
Nodes (36): apply_placement(), AXIS_COLORS, decode_texture(), deg_quat(), euler_matches_core_rotation(), floor_plan(), FloorShape, GizmoDrag (+28 more)

### Community 79 - "theme.rs"
Cohesion: 0.05
Nodes (77): accent(), accent_dim(), accent_hover(), Active, apply(), BAND_HIGH, BAND_LOW, BAND_MID (+69 more)

### Community 80 - "ChannelRef"
Cohesion: 0.12
Nodes (4): lerp(), PlayingScene, count_controls(), ChannelRef

### Community 81 - "call"
Cohesion: 0.22
Nodes (28): add_clips(), add_effect(), add_fixtures(), apply_clip_fields(), build_steps(), call(), changed_scene(), create_scene() (+20 more)

### Community 82 - "timecode.rs"
Cohesion: 0.09
Nodes (22): midi_timecode(), add_frames(), ARTNET_PORT, artnet_timecode(), Chase, chase_starts_follows_and_stops(), CHASE_TOLERANCE_MS, Clock (+14 more)

### Community 83 - "scene_import.rs"
Cohesion: 0.11
Nodes (26): bank_row(), body(), Desk, DETAILS_H, dialog_selects_imports_and_is_one_undo_step(), find(), finish(), INDENT (+18 more)

### Community 84 - "Shuffle"
Cohesion: 0.13
Nodes (5): Engine, PlayingScene, Random, Rng, Shuffle

### Community 85 - "text_field"
Cohesion: 0.07
Nodes (24): CANVAS_COLORS, canvas_swatches(), color_picker(), hsv_color(), HUE_H, parse_hex(), PRESET_COLORS, SV_H (+16 more)

### Community 86 - "OrbitCamera"
Cohesion: 0.22
Nodes (3): OrbitCamera, overview_shows_the_plan_unmirrored(), ray_through_center_hits_target()

### Community 87 - "ShutterEffect"
Cohesion: 0.09
Nodes (19): ShutterEffect, .ALL, Burst, Closed, Lightning, Open, Pulse, RampDown (+11 more)

### Community 88 - "devices.rs"
Cohesion: 0.08
Nodes (19): ARTNET_KEY, DeviceOutput, Driver, ArtNet, EnttecPro, OpenDmx, Sacn, Udmx (+11 more)

### Community 89 - "profile.rs"
Cohesion: 0.07
Nodes (25): add_range_until_every_value_is_used(), beam_angle_order_gives_the_zoom_direction(), CATEGORIES, DMX_CONNECTORS, entity(), entity_text(), fixture_types_detect_kinds_and_keep_keys(), heads_of_a_mode_reach_the_fixture_type() (+17 more)

### Community 90 - "engine.rs"
Cohesion: 0.15
Nodes (13): FadeState, In, Out, MAX_STEP_ADVANCES_PER_TICK, PAN_DEG_PER_S, RELEASE_DARK_MS, RELEASE_LIGHT_MS, SETTLE_MS (+5 more)

### Community 92 - "app.js"
Cohesion: 0.06
Nodes (82): alpha(), api(), applyTheme(), askPin(), buildTabs(), clamp(), colorOf(), contain() (+74 more)

### Community 93 - "runtime.rs"
Cohesion: 0.15
Nodes (11): engine_keeps_running_without_device(), output_keeps_running_after_a_panic_elsewhere(), OutputStatus, Connecting, Error, Running, Stopped, RECONNECT_DELAY (+3 more)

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

### Community 99 - "MapPreset"
Cohesion: 0.09
Nodes (22): default_palette(), MapPreset, .ALL, Bounce, Burst, Butterfly, Explosion, Fire (+14 more)

### Community 100 - "audio_triggers.rs"
Cohesion: 0.09
Nodes (17): compute(), env_key(), EnvState, Failed, Loading, Ready, fire(), is_fader() (+9 more)

### Community 101 - "qxf.rs"
Cohesion: 0.14
Nodes (12): Physics, channel_def(), child(), convert_qxf(), converts_modes_and_kinds(), kind_from_group(), kind_from_preset(), qlc_physical() (+4 more)

### Community 102 - "status.rs"
Cohesion: 0.20
Nodes (14): dot_color(), Link, LinkState, Idle, Ok, Problem, load_color(), LOAD_CRITICAL (+6 more)

### Community 103 - "layout.rs"
Cohesion: 0.14
Nodes (20): ACCENT, both_variants_render_as_pdf_with_several_pages(), builtin_font(), bundled_fonts_have_the_needed_characters(), fit_widths(), INK, MUTED, NOTO_SEMIBOLD (+12 more)

### Community 104 - "egui"
Cohesion: 0.10
Nodes (19): View, body(), caption(), FixtureSettings, hanging_of(), range_row(), SetupView, CELL_H_MAX (+11 more)

### Community 105 - "paint_item"
Cohesion: 0.13
Nodes (26): paint_pad(), turn_dial(), height_bar_only_with_a_target_and_room(), mapping_of(), button_on(), content_rect(), current_target(), current_target_id() (+18 more)

### Community 106 - "stream_deck/tests.rs"
Cohesion: 0.17
Nodes (15): button(), draw_keys(), every_key_and_strip_part_gets_a_picture(), fired(), key_triggers_like_a_touch_button(), lock_blocks_presses_but_not_releases(), long_press_waits(), looks_change_with_the_state_only() (+7 more)

### Community 107 - "ProfileBuilder"
Cohesion: 0.13
Nodes (12): BuilderRequest, Edit, New, Open, Template, FileJob, Export, Import (+4 more)

### Community 108 - "Placement"
Cohesion: 0.20
Nodes (15): core_direction_matches_visualizer(), hanging_moving_head_directions(), angles(), Calibration, CalPoint, finds_position_and_rotation_from_four_marks(), fit(), Head (+7 more)

### Community 109 - "GroupMember"
Cohesion: 0.22
Nodes (4): GroupMember, members_length(), SceneGroup, Show

### Community 110 - "BankScope"
Cohesion: 0.15
Nodes (8): BankScope, All, Bank, Banks, Off, OutsideBank, SceneSettings, Zone

### Community 111 - "Changelog"
Cohesion: 0.12
Nodes (15): Added, Added, Added, Added, Changed, Changed, Changelog, Fixed (+7 more)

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

### Community 116 - "ProgrammerMode"
Cohesion: 0.10
Nodes (12): ProgrammerMode, Blind, Edit, Live, Layer, Live, Programmer, Quick (+4 more)

### Community 117 - "Object"
Cohesion: 0.23
Nodes (8): axes(), Face, FaceDrag, faces(), hit(), MIN_LEN, paint(), SIZE

### Community 118 - "dialog.rs"
Cohesion: 0.23
Nodes (6): HANDLE, label(), LABEL_H, SectionFader, SlotTile, VALUE_H

### Community 119 - "Scene"
Cohesion: 0.09
Nodes (12): EffectKind, .ALL, ChaserFx, ColorFx, ColorMappings, CurveFx, Mappings, MoveFx (+4 more)

### Community 120 - "osc.rs"
Cohesion: 0.18
Nodes (17): decoded(), names_that_cannot_be_addresses_are_skipped(), cmd(), decode(), decode_into(), decodes_messages_and_bundles(), message(), OscArg (+9 more)

### Community 121 - "convert.rs"
Cohesion: 0.14
Nodes (26): angle_range(), capabilities(), channel_kind(), convert_fixture(), default_value(), degrees(), fine_aliases(), Lookup (+18 more)

### Community 122 - "feedback.rs"
Cohesion: 0.13
Nodes (19): diff(), FeedbackStatus, BadTarget, Error, NoTarget, Off, Sending, flag() (+11 more)

### Community 123 - "streamdeck.rs"
Cohesion: 0.23
Nodes (8): close_all(), device_thread(), Entry, locked(), scan_loop(), Shared, Unit, update_entries()

### Community 124 - "mcp.rs"
Cohesion: 0.13
Nodes (13): bridge_command(), installed_bridge(), McpLink, McpStatus, Error, Off, Running, VizJob (+5 more)

### Community 125 - "OutputKind"
Cohesion: 0.29
Nodes (4): OutputKind, .ALL, Devices, Simulation

### Community 126 - "model.rs"
Cohesion: 0.10
Nodes (6): B64, b64_decode(), b64_encode(), Model, ModelPart, part_roundtrip_through_json()

### Community 127 - "plan"
Cohesion: 0.29
Nodes (7): plan, publishing, tag, tag-flag, env, outputs, runs-on

### Community 128 - "streamdeck/tests.rs"
Cohesion: 0.17
Nodes (15): chunks(), encode_image(), key_reports(), lo_hi(), strip_reports(), corner(), device_loop_sends_the_newest_image_and_reports_the_loss(), dials_and_swipes() (+7 more)

### Community 129 - "Command"
Cohesion: 0.14
Nodes (15): Command, Bank, BankStep, Blackout, Master, Refresh, SceneFlash, SceneGo (+7 more)

### Community 130 - "global.rs"
Cohesion: 0.25
Nodes (14): apply(), button(), fader(), hidden_tracking_follow_works(), Input, Press, Value, programmer() (+6 more)

### Community 131 - "super"
Cohesion: 0.24
Nodes (4): glyph(), LIBRARY, paint(), ICON_FAMILY

### Community 132 - "CurveShape"
Cohesion: 0.14
Nodes (13): CurveShape, .ALL, Custom, InverseRamp, Pulse, Ramp, Random, Sine (+5 more)

### Community 133 - "Profile"
Cohesion: 0.12
Nodes (13): AppProfiles, add_head(), current(), distributed(), fit(), super::ProfileBuilder, split(), fine_names() (+5 more)

### Community 135 - "MoveFx"
Cohesion: 0.23
Nodes (4): apply(), circle_goes_round(), local_roundtrip(), MoveFx

### Community 136 - "Ui"
Cohesion: 0.06
Nodes (24): select_all(), ViewCtx, VizView, drag_row(), DragFixtures, drop_marker(), move_objects(), moving_into_rotated_group_keeps_world_place() (+16 more)

### Community 137 - "i18n/mod.rs"
Cohesion: 0.07
Nodes (21): arm(), Armed, civil(), emergency_save(), install(), log_file(), marker_file(), MAX_LOG (+13 more)

### Community 138 - "mcp/src/venue.rs"
Cohesion: 0.43
Nodes (11): add_object(), add_truss_and_hang_fixture(), apply_object(), delete_objects(), get_venue(), num(), object_json(), place_fixtures() (+3 more)

### Community 139 - "media.rs"
Cohesion: 0.07
Nodes (29): add_block_menu(), AddBlock, Audio, Obs, ObsSettings, Video, default_media_track(), free_media_track() (+21 more)

### Community 140 - "Theme"
Cohesion: 0.04
Nodes (40): Theme, .ALL, Contrast, Daylight, Ember, Midnight, Night, Paper (+32 more)

### Community 141 - "gltf_import.rs"
Cohesion: 0.17
Nodes (8): linear_to_srgb(), load(), loads_base_color_texture(), loads_embedded_triangle_with_node_transform(), MAX_TRIANGLES, percent_decode(), RawPart, smooth_normals()

### Community 142 - "enttec_pro.rs"
Cohesion: 0.15
Nodes (11): END, FRAME, KEY_PREFIX, LABEL_SEND_DMX, message(), message_layout(), MESSAGE_LEN, RETRY (+3 more)

### Community 143 - "Kind"
Cohesion: 0.18
Nodes (6): Kind, Added, Changed, Fixed, Other, Removed

### Community 144 - "window.rs"
Cohesion: 0.12
Nodes (23): color(), Mapper, channel_label(), combo(), hint(), LIST_H, MAP_EXT, MapFile (+15 more)

### Community 145 - "Clip"
Cohesion: 0.13
Nodes (13): paint_bands(), paint_beats(), paint_clip(), paint_segments(), paint_triggers(), track_header(), Clip, FadeCurve (+5 more)

### Community 146 - "Serialize"
Cohesion: 0.11
Nodes (9): default_feedback(), APC_MK2_PALETTE, DeviceModel, .ALL, ApcMiniMk2, Generic, matching_output(), MidiDevice (+1 more)

### Community 147 - "send"
Cohesion: 0.18
Nodes (11): Activity, open_pipe(), run(), send(), Status, Connected, Connecting, Error (+3 more)

### Community 148 - "Function"
Cohesion: 0.12
Nodes (14): Function, .ALL, Cells, Color, Focus, Fog, Gobo, Intensity (+6 more)

### Community 149 - "Control"
Cohesion: 0.08
Nodes (27): channel_name(), describe(), describe_mapping(), is_value_control(), Overlay, range_name(), range_of(), t_deleted() (+19 more)

### Community 150 - "FontId"
Cohesion: 0.17
Nodes (4): Doc<'a>, font_name(), FontId, caption()

### Community 151 - "advanced.rs"
Cohesion: 0.22
Nodes (11): advanced(), banks_of(), pick_tile(), Picker, picker_window(), PickTarget, Jump, Protect (+3 more)

### Community 152 - "AudioPlayer"
Cohesion: 0.13
Nodes (8): AudioPlayer, fader_pickup_after_reset(), has_audio(), mute_and_fade(), WaveState, Failed, Loading, Ready

### Community 153 - "assist.rs"
Cohesion: 0.12
Nodes (14): apply_camera(), camera_json(), camera_views_and_values(), find_point(), quality(), quality_key(), VizView, Quality (+6 more)

### Community 154 - "updater.rs"
Cohesion: 0.14
Nodes (12): release_notes(), run_updater(), Updater, UpdateState, Available, Checking, Error, Idle (+4 more)

### Community 155 - "ok"
Cohesion: 0.33
Nodes (11): failed_add_effect_leaves_scene_unchanged(), failed_super_scene_leaves_nothing(), full_workflow(), helpful_errors(), host(), import_scenes_from_a_file(), obs_action_clips(), ok() (+3 more)

### Community 156 - "src/wheel.rs"
Cohesion: 0.18
Nodes (10): ChannelRange, finds_the_same_position_on_another_wheel(), matching_range(), MIN_RAINBOW, MIN_SWEEP, RangeUse, Slot, Sweep (+2 more)

### Community 157 - "streamdeck.rs"
Cohesion: 0.17
Nodes (18): brightness_report(), changes(), feature(), Inputs, JPEG_QUALITY, key_of(), list(), logo_report() (+10 more)

### Community 158 - "file_dialog.rs"
Cohesion: 0.19
Nodes (6): Pending, Purpose, ImportScenes, OpenShow, SaveShowAs, SHOW_EXT

### Community 160 - "builtin_fixture_types"
Cohesion: 0.17
Nodes (12): cv(), demo_is_valid(), demo_show(), empty_show(), ensure_builtin_types(), defaults_are_rendered(), dimmer_effects_dim_rgb_only_fixtures_lit_by_another_scene(), limits_cap_dimmer_and_position() (+4 more)

### Community 161 - ".row"
Cohesion: 0.22
Nodes (14): DragObjects, Tree, TreeAction, Delete, Drop, Duplicate, GroupSelection, NewFolder (+6 more)

### Community 162 - "app/src/obs.rs"
Cohesion: 0.06
Nodes (41): digest(), hash_and_verify(), hash_password(), hex(), MASTER, unlocks(), verify(), auth_matches_obs_websocket_example() (+33 more)

### Community 163 - "wheels.rs"
Cohesion: 0.16
Nodes (13): range_title(), block(), color_of(), GAP, grid(), HEAD_H, release_menu(), SECTION_W (+5 more)

### Community 164 - "ev2.rs"
Cohesion: 0.12
Nodes (21): argb(), DEFAULT_TRUSS_LEN, Ev2Fixture, Ev2Import, import(), imports_geometry_and_fixtures(), node(), RECT_SIZE (+13 more)

### Community 165 - "Problem"
Cohesion: 0.16
Nodes (18): Problem, DuplicateChannel, DuplicateInMode, DuplicateMode, EmptyChannelName, EmptyMode, EmptyModeName, Gap (+10 more)

### Community 166 - "server.rs"
Cohesion: 0.19
Nodes (7): bridge_forwards_to_server(), header(), http_roundtrip(), McpServer, origin_ok(), post(), serve()

### Community 167 - "mcp.rs"
Cohesion: 0.29
Nodes (11): Host, call_tool(), error(), handle(), handle_one(), host(), initialize(), initialize_and_list() (+3 more)

### Community 169 - "wheels_tests.rs"
Cohesion: 0.29
Nodes (7): a_section_fader_stays_within_its_section(), a_tile_sets_the_wheel_and_unused_ranges_are_left_out(), alt_click_makes_a_touch_button_in_the_color(), Desk, different_types_get_their_own_buttons(), sections_with_the_same_name_are_numbered(), spot()

### Community 170 - "Snapshot"
Cohesion: 0.29
Nodes (6): following_is_no_undo_step(), History, LIMIT, live_values_are_undoable(), Snapshot, undo_redo_roundtrip()

### Community 171 - "StreamDecks"
Cohesion: 0.22
Nodes (5): Pending, StreamDecks, Target, Key, Strip

### Community 172 - "blocks.rs"
Cohesion: 0.24
Nodes (8): toggle(), choice(), mixed_row(), multi_block_props(), prepare_props(), selected_blocks(), set_all(), Shared

### Community 173 - "midi.rs"
Cohesion: 0.20
Nodes (4): MidiEvent, MidiHub, parse(), parses_note_and_cc()

### Community 174 - "README.md"
Cohesion: 0.22
Nodes (7): Build from source, DMX interfaces, Documentation, Features, Install, License, Screenshots

### Community 176 - "tools.rs"
Cohesion: 0.10
Nodes (34): any_obj(), apply_scene_fields(), base64(), boolean(), camera_schema(), channel_kind(), clip_schema(), collect_values() (+26 more)

### Community 177 - "StageCanvas"
Cohesion: 0.33
Nodes (4): CanvasMode, Edit, Select, StageCanvas

### Community 179 - "ClipAction"
Cohesion: 0.12
Nodes (17): ClipAction, ApplyGrid, Copy, Cut, Delete, Duplicate, EditScene, Grid (+9 more)

### Community 180 - "Mode"
Cohesion: 0.18
Nodes (8): Mode, Builder, Control, Setup, Sound, .TABS, Touch, Visualizer

### Community 181 - ".effects_tab"
Cohesion: 0.22
Nodes (4): effect_tiles(), FxFile, import_fx(), remove_effect()

### Community 182 - ".subgroup_bar"
Cohesion: 0.33
Nodes (8): Open, SubAction, AddSelection, Delete, New, Rename, ReplaceWithSelection, SetName

### Community 183 - "scene_props.rs"
Cohesion: 0.11
Nodes (27): apply_to_others(), BAR_H, bar_slider(), child(), fit_mapping(), FX_EXT, FxDialog, header() (+19 more)

### Community 184 - "VizView"
Cohesion: 0.09
Nodes (17): DialogKind, ImportEv2, ImportModel, LoadTexture, LoadVenue, SaveVenue, Missing, Mode (+9 more)

### Community 185 - "app.rs"
Cohesion: 0.11
Nodes (14): block_input(), Changes, Installed, Update, ControlViews, edit_preview(), load_step(), LockDialog (+6 more)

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

### Community 190 - "color_picker.rs"
Cohesion: 0.17
Nodes (9): color_swatches(), bar_row(), color(), edit(), LABEL_W, LIST_W, RoomMap, TrackingView (+1 more)

### Community 191 - "PlanShape"
Cohesion: 0.20
Nodes (8): PlanShape, .ALL, BarHorizontal, BarVertical, Effect, Matrix, Round, Square

### Community 192 - "AudioGrid"
Cohesion: 0.19
Nodes (5): audio_segment(), AudioAnalysis, AudioGrid, AudioSegment, grid_helpers()

### Community 193 - "Transform"
Cohesion: 0.25
Nodes (7): Transform, .ALL, Center, HorizontalSymmetry, None, Reverse, VerticalSymmetry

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

### Community 200 - "Mesh"
Cohesion: 0.37
Nodes (9): cone(), cube(), cylinder(), Mesh, meshes_are_valid(), plane(), truss(), tube() (+1 more)

### Community 201 - "app/src/profiles.rs"
Cohesion: 0.23
Nodes (10): delete(), file(), load_all(), load_user(), save(), sort(), sort_user(), today() (+2 more)

### Community 202 - "Dialog<'a>"
Cohesion: 0.08
Nodes (8): body(), Dialog<'a>, DialogResult, Kind, Cancel, Primary, Secondary, Segmented<'a, T>

### Community 203 - "Touch surface"
Cohesion: 0.50
Nodes (4): Adding elements, Editing, Operating, Touch surface

### Community 204 - "Discord status"
Cohesion: 0.50
Nodes (3): Discord status, For developers, Requirements

### Community 205 - "MoveShape"
Cohesion: 0.20
Nodes (7): MoveShape, .ALL, Circle, Curve, Line, Points, Polygon

### Community 206 - "build-local-artifacts"
Cohesion: 0.22
Nodes (9): container, if, name, needs, runs-on, strategy, build-local-artifacts, fail-fast (+1 more)

### Community 207 - "ButtonStyle"
Cohesion: 0.25
Nodes (8): ButtonStyle, .ALL, Image, Led, Normal, Outline, Round, Switch

### Community 208 - "Fader"
Cohesion: 0.14
Nodes (9): Fader, FaderEvent, Changed, None, Release, ToggleFx, FaderRange, fader_ranges() (+1 more)

### Community 209 - "plain"
Cohesion: 0.38
Nodes (8): cells(), Column, columns(), plain(), Style, Table, PatchRow, Doc

### Community 210 - "Stream Deck"
Cohesion: 0.22
Nodes (9): Devices, Dials, For developers, Good to know, Look of the keys, Pages, Setting up, Stream Deck (+1 more)

### Community 211 - "qlc-bundle.rs"
Cohesion: 0.22
Nodes (8): git(), main(), run(), dedupe_keys(), git(), main(), qxf_files(), run()

### Community 212 - "hid.rs"
Cohesion: 0.43
Nodes (3): HID, lock(), with()

### Community 213 - "Event"
Cohesion: 0.25
Nodes (8): Event, Connected, DialPress, DialTurn, Gone, Key, Sensor, Swipe

### Community 214 - "Port"
Cohesion: 0.20
Nodes (5): hidapi::HidDevice, Port, run_device(), send_next(), Fake

### Community 215 - "bridge.rs"
Cohesion: 0.17
Nodes (7): Fake, Cursor, dechunk(), error_for(), forward(), not_running_gives_error_with_id(), run()

### Community 216 - "UpdateBadge"
Cohesion: 0.29
Nodes (7): UpdateBadge, Available, Busy, Error, Installed, InstallerStarted, None

### Community 217 - "Discord"
Cohesion: 0.27
Nodes (4): Discord, long_text_is_cut(), shorten(), show_name_only_when_allowed()

### Community 218 - "TouchKind"
Cohesion: 0.20
Nodes (8): TouchKind, Button, Color, Fader, Knob, Label, Tracking, Xy

### Community 219 - "DeckInfo"
Cohesion: 0.33
Nodes (5): DeckInfo, DeckState, Connected, Error, Found

### Community 220 - "Grip"
Cohesion: 0.40
Nodes (5): Grip, Body, Corner, EdgeX, EdgeY

### Community 221 - "v1.9.0 - 2026-12-21"
Cohesion: 0.50
Nodes (4): Added, Changed, Fixed, v1.9.0 - 2026-12-21

### Community 222 - "Mounting"
Cohesion: 0.40
Nodes (5): Mounting, Half, Left, Swapped, Upright

### Community 223 - "props.rs"
Cohesion: 0.12
Nodes (19): renumber(), apply_texture(), TexAction, Builtin, Load, Set, aim_fixtures(), color_field() (+11 more)

### Community 224 - "show.rs"
Cohesion: 0.09
Nodes (31): address_map_marks_ranges(), aim_moving_head_respects_limits(), duplicate_zone_copies_scenes_behind_original(), free_scenes_get_a_bank(), groups_follow_fixture_removal(), json_roundtrip(), LEGACY_UNIVERSES, id_type! (+23 more)

### Community 225 - "AppState"
Cohesion: 0.11
Nodes (9): AppState, Focus, Bank, Effect, Scenes, Timeline, PatchForm, TimelineView (+1 more)

### Community 226 - "Protocol"
Cohesion: 0.50
Nodes (4): Protocol, Main, Mini, Original

### Community 229 - "Serialize"
Cohesion: 0.27
Nodes (7): bx(), find_box(), mp4_duration_ms(), reads_mp4_length(), VideoOutput, Browser, Media

### Community 230 - "views/sound.rs"
Cohesion: 0.13
Nodes (22): AUDIO_EXT, audio_files(), BAR_H, clock(), crossfade_bar(), deck_color(), DECK_H, deck_name() (+14 more)

### Community 231 - "look.rs"
Cohesion: 0.23
Nodes (16): color_wheel_gets_nearest_slot(), is_color(), Look, LookTarget, Channel, VirtualDimmer, nearest_slot(), position_in_degrees() (+8 more)

### Community 232 - "announce"
Cohesion: 0.25
Nodes (9): env, if, needs, runs-on, env, env, BUILD_MANIFEST_NAME, GH_TOKEN (+1 more)

### Community 233 - "src/tracking.rs"
Cohesion: 0.24
Nodes (5): all_cells(), DEFAULT_HEIGHT, half(), MIN_TOP_HEIGHT, white()

### Community 234 - "plan.rs"
Cohesion: 0.27
Nodes (7): clamp(), default_position(), grid(), grid_fits_inside(), MARGIN, row(), row_is_evenly_spread()

### Community 235 - "drag.rs"
Cohesion: 0.39
Nodes (3): drag_number(), endless_delta(), raw_available()

### Community 236 - "release.ps1"
Cohesion: 0.60
Nodes (3): Fail(), Run(), Undo()

### Community 237 - "Easing"
Cohesion: 0.22
Nodes (8): Easing, .ALL, Custom, EaseIn, EaseInOut, EaseOut, EaseOutIn, Linear

### Community 239 - "DeckState"
Cohesion: 0.25
Nodes (7): DeckState, Empty, Ended, Fading, Paused, Playing, Ready

### Community 240 - "pointer"
Cohesion: 0.67
Nodes (3): hovering(), os_cursor(), pointer()

### Community 241 - "video_out.rs"
Cohesion: 0.12
Nodes (18): CHUNK, DEFAULT_PORT, get(), header(), host_ok(), lock(), media_id(), mime() (+10 more)

### Community 243 - "arc"
Cohesion: 0.25
Nodes (3): ICON_PNG, texture(), window_icon()

### Community 244 - "label_tokens"
Cohesion: 0.32
Nodes (5): label_with_glyphs(), label_tokens(), LabelPart, Icon, Text

### Community 245 - "v1.7.0 - 2026-11-30"
Cohesion: 0.50
Nodes (4): Added, Changed, Fixed, v1.7.0 - 2026-11-30

### Community 246 - "super"
Cohesion: 0.32
Nodes (4): on_switches(), roundtrip(), switch_value(), SWITCHES

### Community 249 - "ChaserPreset"
Cohesion: 0.25
Nodes (7): ChaserPreset, .ALL, Fill, Inward, Outward, Random, Single

### Community 250 - "Speed"
Cohesion: 0.25
Nodes (4): EaseScope, Cycle, Leg, Speed

### Community 251 - "palettes.rs"
Cohesion: 0.57
Nodes (6): builtin(), load_user(), named(), NamedPalette, path(), save_user()

### Community 252 - "GroupAction"
Cohesion: 0.29
Nodes (7): GroupAction, AddSelection, Delete, New, Rename, Select, SetName

### Community 253 - "Effect"
Cohesion: 0.36
Nodes (8): apply_effect(), apply_effect_hold(), feature_levels(), luma(), to_rgb(), write_colors(), ch(), Effect

### Community 254 - "Drag"
Cohesion: 0.29
Nodes (7): Drag, FadeIn, FadeOut, Lead, Left, Move, Right

### Community 256 - "Kind"
Cohesion: 0.29
Nodes (7): Kind, Bar, Blinder, Fog, Laser, Moving, Par

### Community 257 - "with"
Cohesion: 0.29
Nodes (7): with, merge-multiple, name, path, pattern, persist-credentials, submodules

### Community 258 - "block_props"
Cohesion: 0.40
Nodes (4): block_props(), chip(), name_pick(), obs_props()

### Community 259 - "Arrange"
Cohesion: 0.33
Nodes (6): Arrange, AlignH, AlignV, Grid, Reset, Row

### Community 260 - "SceneKind"
Cohesion: 0.33
Nodes (4): SceneKind, Fx, Static, Super

### Community 261 - "Layer"
Cohesion: 0.33
Nodes (4): Layer, .ALL, Blend, Cover

### Community 262 - "OflError"
Cohesion: 0.40
Nodes (4): OflError, Invalid, Json, Skip

### Community 272 - "measure.rs"
Cohesion: 0.26
Nodes (4): End, Measure, snap_points(), SNAP_PX

### Community 276 - "mcp/src/profiles.rs"
Cohesion: 0.14
Nodes (12): DEFAULT_PORT, MemoryProfiles, ProfileStore, create_list_update_delete(), delete(), format(), get(), list() (+4 more)

### Community 348 - "views/touch.rs"
Cohesion: 0.05
Nodes (59): moved_out(), programmer_rail(), t(), presets(), audio_control(), missing_alert(), show(), window_buttons() (+51 more)

## Knowledge Gaps
- **761 isolated node(s):** `Update`, `Loading`, `Loading`, `Failed`, `Added` (+756 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1950 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **22 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Engine` connect `ChannelRef` to `library_panel.rs`, `global.rs`, `programmer.rs`, `core/src/lib.rs`, `Ui`, `i18n/mod.rs`, `mapping/mod.rs`, `replace_dialog.rs`, `Theme`, `mcp/src/venue.rs`, `window.rs`, `mcp/src/profiles.rs`, `Control`, `advanced.rs`, `AudioPlayer`, `rig.rs`, `tests.rs`, `fx_ui.rs`, `builtin_fixture_types`, `app/src/obs.rs`, `wheels.rs`, `t`, `mcp.rs`, `FixtureAction`, `scene_grid.rs`, `Snapshot`, `.end_frame`, `wheels_tests.rs`, `Calibrate`, `replace.rs`, `DmxCraftApp`, `settings_window.rs`, `tools.rs`, `remote/mod.rs`, `.subgroup_bar`, `sync/mod.rs`, `scene_props.rs`, `app.rs`, `src/heads.rs`, `DmxOutput`, `stage.rs`, `color_picker.rs`, `Sync`, `control/timeline.rs`, `stream_deck.rs`, `.feedback`, `app/src/audio.rs`, `Show`, `ChannelRef`, `call`, `timecode.rs`, `scene_import.rs`, `Shuffle`, `text_field`, `engine.rs`, `views/touch.rs`, `runtime.rs`, `show.rs`, `AppState`, `audio_triggers.rs`, `egui`, `paint_item`, `stream_deck/tests.rs`, `ProfileBuilder`, `ProgrammerMode`, `feedback.rs`, `mcp.rs`?**
  _High betweenness centrality (0.155) - this node is a cross-community bridge._
- **Are the 253 inferred relationships involving `t()` (e.g. with `.apply_menu()` and `.autosave_tick()`) actually correct?**
  _`t()` has 253 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Update`, `Loading`, `Loading` to the rest of the system?**
  _761 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `SoundPlayer` be split into smaller, more focused modules?**
  _Cohesion score 0.12380952380952381 - nodes in this community are weakly interconnected._
- **Why does `Show` connect `Show` to `Kind`, `library_panel.rs`, `SoundPlayer`, `import.rs`, `stream_deck/render.rs`, `programmer.rs`, `core/src/lib.rs`, `MoveFx`, `fx.rs`, `replace_dialog.rs`, `mapping/mod.rs`, `media.rs`, `ChannelRef`, `window.rs`, `measure.rs`, `Control`, `Control`, `rig.rs`, `tests.rs`, `ofl/src/lib.rs`, `missing_audio.rs`, `autosave.rs`, `builtin_fixture_types`, `app/src/obs.rs`, `FixtureAction`, `scene_grid.rs`, `Snapshot`, `.end_frame`, `wheels_tests.rs`, `deck.rs`, `replace.rs`, `DmxCraftApp`, `tools.rs`, `StageCanvas`, `replace/tests.rs`, `remote/mod.rs`, `src/touch.rs`, `sync/mod.rs`, `scene_props.rs`, `app.rs`, `src/heads.rs`, `Venue`, `color_picker.rs`, `Timeline`, `plan_replace`, `stage_canvas.rs`, `feature.rs`, `motion.rs`, `viz/mod.rs`, `theme.rs`, `ChannelRef`, `call`, `timecode.rs`, `scene_import.rs`, `OrbitCamera`, `engine.rs`, `views/touch.rs`, `runtime.rs`, `ChannelKind`, `show.rs`, `AppState`, `layout.rs`, `egui`, `paint_item`, `stream_deck/tests.rs`, `src/tracking.rs`, `Placement`, `GroupMember`, `BankScope`, `snap.rs`, `patch_export.rs`, `Object`, `Scene`, `Effect`?**
  _High betweenness centrality (0.097) - this node is a cross-community bridge._
- **Should `library_panel.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.12258064516129032 - nodes in this community are weakly interconnected._
- **Why does `t()` connect `views/touch.rs` to `library_panel.rs`, `discord.rs`, `block_props`, `programmer.rs`, `Profile`, `Ui`, `i18n/mod.rs`, `replace_dialog.rs`, `media.rs`, `dialog.rs`, `Theme`, `viz/library.rs`, `window.rs`, `Clip`, `measure.rs`, `changelog.rs`, `Control`, `advanced.rs`, `assist.rs`, `fx_ui.rs`, `file_dialog.rs`, `missing_audio.rs`, `.row`, `wheels.rs`, `t`, `FixtureAction`, `scene_grid.rs`, `Calibrate`, `blocks.rs`, `deck.rs`, `DmxCraftApp`, `settings_window.rs`, `.effects_tab`, `.subgroup_bar`, `scene_props.rs`, `app.rs`, `Venue`, `stage.rs`, `color_picker.rs`, `control/timeline.rs`, `app/src/profiles.rs`, `titlebar.rs`, `Dialog<'a>`, `viz/mod.rs`, `Fader`, `plain`, `scene_import.rs`, `text_field`, `Discord`, `props.rs`, `textures.rs`, `AppState`, `status.rs`, `layout.rs`, `egui`, `views/sound.rs`, `paint_item`, `ProfileBuilder`, `snap.rs`, `Designed`, `patch_export.rs`, `palettes.rs`?**
  _High betweenness centrality (0.083) - this node is a cross-community bridge._