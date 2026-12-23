# Graph Report - DmxCraft  (2026-12-23)

## Corpus Check
- 223 files · ~458,500 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 22 file(s) not represented in the graph (top: (none) 5, .ttf 4, .ico 2)

## Summary
- 6469 nodes · 16809 edges · 274 communities (249 shown, 25 thin omitted)
- Extraction: 96% EXTRACTED · 4% INFERRED · 0% AMBIGUOUS · INFERRED: 748 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `7bb7365b`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- SoundPlayer
- library_panel.rs
- discord.rs
- import.rs
- stream_deck/render.rs
- programmer.rs
- tools.rs
- steps
- fx.rs
- replace_dialog.rs
- .pads_ui
- ChannelRef
- dialog.rs
- viz/library.rs
- jobs
- with
- vm116.rs
- OBS integration
- props.rs
- MenuAction
- Mapping
- changelog.rs
- Icon
- core/src/audio.rs
- rig.rs
- steps
- host
- tests.rs
- audio_trigger_ui.rs
- Note
- ofl/src/lib.rs
- missing_audio.rs
- timeline/tests.rs
- dmxcraft
- runtime.rs
- t
- updater.rs
- DMXCraft – UI guidelines
- system_fonts.rs
- FixtureAction
- scene_grid.rs
- replace.rs
- .end_frame
- deck.rs
- viz/render.rs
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
- props.rs
- network.rs
- DmxOutput
- stage.rs
- Knob<'a>
- Sync
- Scene
- control/timeline.rs
- plan_replace
- steps
- stream_deck.rs
- stage_canvas.rs
- app/src/audio.rs
- Show
- feature.rs
- titlebar.rs
- Gpu
- motion.rs
- Obs
- viz/mod.rs
- theme.rs
- SoundBoard
- MapPreset
- timecode.rs
- scene_import.rs
- Shuffle
- app.rs
- OrbitCamera
- ShutterEffect
- devices.rs
- profile.rs
- engine.rs
- Toggle<'a>
- app.js
- dialog.rs
- ChannelKind
- textures.rs
- CapabilityKind
- pdf.rs
- udmx.rs
- fx/mapping.rs
- audio_triggers.rs
- qxf.rs
- status.rs
- layout.rs
- file.rs
- paint_item
- stream_deck/tests.rs
- crash.rs
- Placement
- model.rs
- Theme
- Changelog
- duration
- snap.rs
- Designed
- patch_export.rs
- ProgrammerMode
- Object
- Scene
- osc.rs
- convert.rs
- feedback.rs
- StreamDecks
- mcp.rs
- OutputKind
- Clip
- plan
- streamdeck/tests.rs
- Command
- global.rs
- super
- CurveShape
- Profile
- ui_tests.rs
- MoveFx
- patch_grid.rs
- i18n/mod.rs
- mcp/src/venue.rs
- media.rs
- fx_ui.rs
- .update
- enttec_pro.rs
- Kind
- t
- paint_clip
- autosave.rs
- IconButton
- Function
- app/src/profiles.rs
- DmxFrame
- gltf_import.rs
- AudioPlayer
- SlotKind
- updater.rs
- FontId
- .push
- streamdeck.rs
- file_dialog.rs
- FxHasher
- varispeed.rs
- outline.rs
- app/src/obs.rs
- ChannelDef
- ev2.rs
- Problem
- server.rs
- mcp.rs
- Calibrate
- stream_deck/look.rs
- Snapshot
- AudioGrid
- EffectKind
- midi.rs
- README.md
- tools.rs
- stage_editor.rs
- ClipAction
- .marker_lane
- src/wheel.rs
- fixture_settings.rs
- scene_props.rs
- send
- Source
- Keyboard and MIDI mapping
- AI assistant (MCP)
- 3D visualizer
- ColorPreset
- color_picker.rs
- PlanShape
- .camera_points
- Transform
- SOUND tab
- super
- env
- OSC, tempo and timecode
- .feedback
- de.rs
- run_device
- Capability
- Dialog<'a>
- Touch surface
- Discord status
- MoveShape
- build-local-artifacts
- TouchItem
- Fader
- Fader
- Stream Deck
- qlc-bundle.rs
- hid.rs
- Event
- Discord
- bridge.rs
- UpdateBadge
- GroupMember
- Mesh
- DeckInfo
- blocks.rs
- lock.rs
- Mounting
- Deserialize
- show.rs
- Category
- Protocol
- StreamDecks
- FooterButton<'a>
- palettes.rs
- ProgrammerMode
- look.rs
- announce
- Show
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
- Value
- v1.7.0 - 2026-11-30
- super
- Kind
- plain
- Fake
- Speed
- Prepare
- Target
- ok
- .show_items
- FadeCurve
- with
- v1.8.0 - 2026-12-09
- step
- ChaserPreset
- TriggerBand
- Status
- Layer
- ObsAction
- Physics
- MatchRule
- SceneKind
- OutlineTab
- FxPreview
- measure.rs
- mcp/src/profiles.rs
- views/touch.rs

## God Nodes (most connected - your core abstractions)
1. `Ui` - 363 edges
2. `Engine` - 318 edges
3. `t()` - 306 edges
4. `Show` - 266 edges
5. `AppState` - 163 edges
6. `Icon` - 125 edges
7. `ViewCtx` - 116 edges
8. `Timeline` - 102 edges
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

### Community 1 - "library_panel.rs"
Cohesion: 0.10
Nodes (19): UserProfile, LibraryDrag, BuilderRequest, Edit, New, Open, Template, template() (+11 more)

### Community 2 - "discord.rs"
Cohesion: 0.14
Nodes (11): APPLICATION_ID, FRAME_MAX, MIN_GAP, OP_CLOSE, OP_FRAME, OP_HANDSHAKE, OP_PING, OP_PONG (+3 more)

### Community 3 - "import.rs"
Cohesion: 0.11
Nodes (38): Item, address_wins_over_name_and_every_fixture_is_used_once(), by_name(), cv(), empty(), FixtureLink, FixtureMatch, FixtureMatchEntry (+30 more)

### Community 4 - "stream_deck/render.rs"
Cohesion: 0.11
Nodes (11): arrange(), ATLAS_W, cut_out(), cut_out_skips_the_row_padding(), Done, GAP, IMAGE_PX, images_are_arranged_without_overlap() (+3 more)

### Community 5 - "programmer.rs"
Cohesion: 0.16
Nodes (26): category_list(), color_bar(), current(), elide(), fader(), fader_groups(), fader_label(), FaderGroup (+18 more)

### Community 6 - "tools.rs"
Cohesion: 0.10
Nodes (35): any_obj(), apply_scene_fields(), base64(), boolean(), build_steps(), camera_schema(), channel_kind(), clip_schema() (+27 more)

### Community 7 - "steps"
Cohesion: 0.09
Nodes (22): env, CARGO_TERM_COLOR, jobs, test, os, name, on, pull_request (+14 more)

### Community 8 - "fx.rs"
Cohesion: 0.15
Nodes (32): all_presets_render_every_beam(), apply(), apply_effect(), apply_effect_hold(), Beam, beams(), burst_width_widens_rings(), color_span() (+24 more)

### Community 9 - "replace_dialog.rs"
Cohesion: 0.11
Nodes (14): dialog_keeps_its_size_and_replaces(), dim(), FUNCTION_W, locked_closes_the_dialog(), MAX_MOVES, Open, PICKER_W, ReplaceDialog (+6 more)

### Community 10 - ".pads_ui"
Cohesion: 0.10
Nodes (22): AUDIO_EXT, audio_files(), BAR_H, clock(), crossfade_bar(), deck_color(), DECK_H, deck_name() (+14 more)

### Community 12 - "dialog.rs"
Cohesion: 0.21
Nodes (6): HANDLE, label(), LABEL_H, SectionFader, SlotTile, VALUE_H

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

### Community 18 - "props.rs"
Cohesion: 0.09
Nodes (25): DialogKind, ImportEv2, ImportModel, LoadTexture, LoadVenue, SaveVenue, renumber(), apply_texture() (+17 more)

### Community 19 - "MenuAction"
Cohesion: 0.06
Nodes (30): MenuAction, About, AudioFade, AudioMaster, AudioMute, CheckUpdates, DmxLevels, ExportPatchList (+22 more)

### Community 20 - "Mapping"
Cohesion: 0.05
Nodes (45): MapFile, add_find_and_json(), ButtonMode, Toggle, Value, channels_key(), Control, AudioFade (+37 more)

### Community 21 - "changelog.rs"
Cohesion: 0.14
Nodes (21): browser(), EMBEDDED, every_known_group_has_its_own_mark_and_color(), Group, group_title(), installed(), parse(), plain() (+13 more)

### Community 22 - "Icon"
Cohesion: 0.02
Nodes (86): Icon, AlignH, AlignV, ArrangeGrid, ArrangeRow, ArrowsH, Builder, Camera (+78 more)

### Community 23 - "core/src/audio.rs"
Cohesion: 0.12
Nodes (30): analyze(), bands_separate_kick_and_hats(), bassline_and_intro_keep_the_grid(), BPM_MAX, BPM_MIN, detect_grid(), detect_segments(), energy_curve() (+22 more)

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
Nodes (57): a_pulsing_dimmer_effect_does_not_pull_the_position_down(), blending_does_not_depend_on_the_order_of_values(), blind_keeps_output_but_monitor_shows_edits(), color_fx_drives_rgb_and_moves(), crossfade_is_a_morph(), cv(), defaults_are_rendered(), dimmer_effects_dim_rgb_only_fixtures_lit_by_another_scene() (+49 more)

### Community 28 - "audio_trigger_ui.rs"
Cohesion: 0.27
Nodes (9): apply_trigger_pick(), trigger_cx(), trigger_ui(), TriggerAction, CancelPick, None, Pick, TriggerCx (+1 more)

### Community 29 - "Note"
Cohesion: 0.05
Nodes (41): Note, .ALL, AmberFolded, AnglesClamped, AnglesKept, BrightnessToDimmer, CellsDropped, CellsRepeated (+33 more)

### Community 30 - "ofl/src/lib.rs"
Cohesion: 0.13
Nodes (13): OflError, Invalid, Json, Skip, best_match_finds_easy_view_names(), embedded_library_has_ofl_and_qlc(), embedded_library_loads(), EMBEDDED_OFL (+5 more)

### Community 31 - "missing_audio.rs"
Cohesion: 0.21
Nodes (12): AUDIO_EXT, CHECK_EVERY, file_name(), finds_missing_and_relinks_keeping_cut(), folder_search_matches_file_names(), index_folder(), missing_id(), MissingAudio (+4 more)

### Community 32 - "timeline/tests.rs"
Cohesion: 0.06
Nodes (36): fill(), panels_keep_their_size_when_the_window_is_minimized(), sizes(), SMALLEST, Steady, layer_goes_to_all_even_if_the_first_already_has_it(), light_settings_leave_media_blocks_alone(), mixed_switch_turns_all_on_first() (+28 more)

### Community 33 - "dmxcraft"
Cohesion: 0.80
Nodes (5): dmxcraft, dmxcraft-core, dmxcraft-mcp, dmxcraft-ofl, dmxcraft-output

### Community 34 - "runtime.rs"
Cohesion: 0.15
Nodes (11): engine_keeps_running_without_device(), output_keeps_running_after_a_panic_elsewhere(), OutputStatus, Connecting, Error, Running, Stopped, RECONNECT_DELAY (+3 more)

### Community 36 - "t"
Cohesion: 0.05
Nodes (60): kind_color(), capability_fields(), card_row(), category_label(), check(), color_label(), FileJob, Export (+52 more)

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
Nodes (32): FixtureAction, AddToGroup, Copy, CopyLayout, Cut, Delete, Duplicate, InvertOrder (+24 more)

### Community 41 - "scene_grid.rs"
Cohesion: 0.07
Nodes (54): CARD_H, COMPACT_H, programmer_values(), Action, Bank, Compact, CreateSuper, Delete (+46 more)

### Community 42 - "replace.rs"
Cohesion: 0.13
Nodes (25): FixtureType, apply_replace(), apply_to_engine(), axis_range(), ChannelRow, context(), count_controls(), Ctx (+17 more)

### Community 43 - ".end_frame"
Cohesion: 0.07
Nodes (58): alt_click(), bank_step_wraps(), button(), button_rect(), channel_mapping_sets_live_value(), channel_name(), color(), default_feedback() (+50 more)

### Community 44 - "deck.rs"
Cohesion: 0.10
Nodes (24): MK2, PLUS, add_page(), add_deck_page(), arrow_keys_stay_on_the_grid(), bank_fills_the_free_keys_once(), BODY_PAD, deck_grid_of() (+16 more)

### Community 45 - "viz/render.rs"
Cohesion: 0.07
Nodes (23): ADDITIVE, BLOOM_LEVELS, DEPTH, Frame3d, fullscreen_pipeline(), Globals, HDR, Instance (+15 more)

### Community 46 - "DMXCraft – notes for AI assistants"
Cohesion: 0.40
Nodes (4): DMXCraft – notes for AI assistants, Orientation (save tokens), Rules, Structure

### Community 47 - "DmxCraftApp"
Cohesion: 0.15
Nodes (3): DmxCraftApp, fill_types(), RecoveryInfo

### Community 48 - "settings_window.rs"
Cohesion: 0.05
Nodes (60): DeviceModel, .ALL, ApcMiniMk2, Generic, matching_output(), MidiDevice, cable_belongs_to_one_universe(), DECK_BRIGHTNESS (+52 more)

### Community 49 - "replace/tests.rs"
Cohesion: 0.21
Nodes (34): a_type_the_show_already_uses_is_not_overwritten(), cells_map_one_to_one(), cmy(), cmy_flags_and_mixed_colors(), color_wheel_to_rgb_and_back(), details_list_every_channel(), drgb(), effect_scenes_open_the_new_dimmer() (+26 more)

### Community 50 - "menu.rs"
Cohesion: 0.09
Nodes (11): begin(), context(), ICON_SLOT, item(), ITEM_H, MenuItem, MenuItem<'a>, MIN_W (+3 more)

### Community 51 - "remote/mod.rs"
Cohesion: 0.05
Nodes (51): addresses(), APP_JS, apply(), CLIENT_TIMEOUT, Cmd, Color, Press, Track (+43 more)

### Community 52 - "src/touch.rs"
Cohesion: 0.07
Nodes (29): neighbor(), label_with_glyphs(), deck_page_holds_one_element_per_key(), deck_pages_load_and_deleted_pages_leave_no_target(), DeckSlot, Dial, Key, images_are_pruned_and_old_integer_positions_load() (+21 more)

### Community 53 - "send_frame"
Cohesion: 0.11
Nodes (16): Box<dyn serialport::SerialPort>, BREAK, DMX_BAUD, DmxLine, frame_is_break_mark_startcode_and_512_channels(), frame_over_pseudo_terminal(), FRAME_TIME, FTDI_VENDOR_ID (+8 more)

### Community 54 - "time_field.rs"
Cohesion: 0.12
Nodes (16): click_opens_a_number_for_typing(), COMPACT_W, dragging_still_counts_and_opens_nothing(), escape_leaves_the_value_alone(), FINE_STEP_MS, format(), MAX_MS, paint_unit() (+8 more)

### Community 55 - "sync/mod.rs"
Cohesion: 0.11
Nodes (17): FeedbackConfig, Config, DEFAULT_OSC_PORT, find_scene(), Info, LINK_PEER_TIMEOUT, Listener, midi_timecode() (+9 more)

### Community 57 - "src/heads.rs"
Cohesion: 0.10
Nodes (29): a_layout_without_heads_turns_recognition_off(), bar(), blocks_are_found_between_master_channels(), ch(), channels_of_the_fixture_are_set_on_their_head(), detect_heads(), distribute_blocks(), FixtureType (+21 more)

### Community 58 - "props.rs"
Cohesion: 0.07
Nodes (20): aiming_a_moving_head_inverts_its_direction(), Environment, fixture_folders_are_exclusive(), FixtureFolder, hang_below_nearest_truss(), IDENTITY, Material, moving_head_aim() (+12 more)

### Community 59 - "network.rs"
Cohesion: 0.13
Nodes (22): artnet_arrives_at_the_destination(), ARTNET_BROADCAST, artnet_destination(), ARTNET_LEN, artnet_packet(), artnet_packet_layout(), ARTNET_PORT, channels() (+14 more)

### Community 60 - "DmxOutput"
Cohesion: 0.07
Nodes (9): DmxFrame, NullOutput, RecordingOutput, DmxOutput, OutputConfig, OutputError, NotFound, Transfer (+1 more)

### Community 61 - "stage.rs"
Cohesion: 0.08
Nodes (38): select_all(), click_selection(), copy_look(), fx_button(), GroupAction, AddSelection, Delete, New (+30 more)

### Community 63 - "Sync"
Cohesion: 0.15
Nodes (11): artnet_timecode_arrives_over_udp(), listen(), ListenStatus, Error, Listening, Off, lock(), osc_arrives_over_udp() (+3 more)

### Community 65 - "Scene"
Cohesion: 0.10
Nodes (22): remove_effect(), Scene, audio_grid_sets_tempo_and_offset(), duration_stops_at_the_next_block_and_keeps_whole_beats(), fade_curve_fast_then_slow(), fades(), GridMode, Beat (+14 more)

### Community 66 - "control/timeline.rs"
Cohesion: 0.07
Nodes (31): audio_marks(), AUDIO_TRACK_H, DEFAULT_CLIP_MS, Drag, FadeIn, FadeOut, Lead, Left (+23 more)

### Community 67 - "plan_replace"
Cohesion: 0.18
Nodes (9): K, Layout<'a>, MIX, NAMED, ranged(), SAME, shutter_value(), Tx<'a> (+1 more)

### Community 68 - "steps"
Cohesion: 0.10
Nodes (19): jobs, msi, runs-on, steps, name, on, push, workflow_dispatch (+11 more)

### Community 69 - "stream_deck.rs"
Cohesion: 0.05
Nodes (38): AppState, Focus, Bank, Effect, Scenes, Timeline, Mode, Builder (+30 more)

### Community 70 - "stage_canvas.rs"
Cohesion: 0.13
Nodes (21): AMBER, BOX, Camera, fit(), fixture_pos(), fixture_rect(), live_colors(), paint_effects() (+13 more)

### Community 71 - "app/src/audio.rs"
Cohesion: 0.13
Nodes (18): a_slow_scene_does_not_make_the_music_jump(), analysis(), analyze_file(), cache_file(), DECLICK, decoder(), duration_ms(), has_sound() (+10 more)

### Community 72 - "Show"
Cohesion: 0.11
Nodes (11): Show, .VIRTUAL_DIMMER, Fixture, Group, PatchError, BadUniverse, OutOfRange, Overlap (+3 more)

### Community 73 - "feature.rs"
Cohesion: 0.17
Nodes (14): apply_levels(), block(), chaser_levels(), ChaserFx, curve_levels(), curve_phasing_shifts_beams(), CurveFx, custom_value() (+6 more)

### Community 74 - "titlebar.rs"
Cohesion: 0.14
Nodes (23): AudioInfo, clip(), delete(), HEIGHT, k(), levels(), lock(), main_menu() (+15 more)

### Community 75 - "Gpu"
Cohesion: 0.17
Nodes (7): Bloom, buffer(), Gpu, GpuMesh, sampler_entry(), Shadows, Targets

### Community 76 - "motion.rs"
Cohesion: 0.17
Nodes (14): a_line_uses_the_whole_field(), along(), catmull(), dist(), insert_and_remove_points(), lerp(), points_jump(), points_travel_the_closed_path() (+6 more)

### Community 77 - "Obs"
Cohesion: 0.16
Nodes (9): browser_mode_creates_the_browser_source_and_serves_the_page(), Catalog, connects_and_plays_video_block(), engine(), fake_obs(), Obs, VideoPlay, wait() (+1 more)

### Community 78 - "viz/mod.rs"
Cohesion: 0.07
Nodes (42): ViewCtx, apply_placement(), AXIS_COLORS, decode_texture(), deg_quat(), euler_matches_core_rotation(), floor_plan(), FloorShape (+34 more)

### Community 79 - "theme.rs"
Cohesion: 0.05
Nodes (77): accent(), accent_dim(), accent_hover(), Active, apply(), BAND_HIGH, BAND_LOW, BAND_MID (+69 more)

### Community 80 - "SoundBoard"
Cohesion: 0.09
Nodes (15): PadFace, Deck, DECKS, default_board_is_not_saved_and_old_shows_load(), file_name(), MIN_WIDTH, Pad, pad_grid_keeps_used_pads() (+7 more)

### Community 81 - "MapPreset"
Cohesion: 0.09
Nodes (22): default_palette(), MapPreset, .ALL, Bounce, Burst, Butterfly, Explosion, Fire (+14 more)

### Community 82 - "timecode.rs"
Cohesion: 0.10
Nodes (20): add_frames(), ARTNET_PORT, artnet_timecode(), Chase, chase_starts_follows_and_stops(), CHASE_TOLERANCE_MS, Clock, clock_freewheels_and_holds() (+12 more)

### Community 83 - "scene_import.rs"
Cohesion: 0.11
Nodes (22): bank_row(), Desk, DETAILS_H, dialog_selects_imports_and_is_one_undo_step(), find(), finish(), INDENT, labels() (+14 more)

### Community 84 - "Shuffle"
Cohesion: 0.13
Nodes (5): Engine, PlayingScene, Random, Rng, Shuffle

### Community 85 - "app.rs"
Cohesion: 0.10
Nodes (15): block_input(), Changes, Installed, Update, ControlViews, edit_preview(), load_step(), LockDialog (+7 more)

### Community 86 - "OrbitCamera"
Cohesion: 0.09
Nodes (17): apply_camera(), camera_json(), camera_views_and_values(), find_point(), quality(), quality_key(), VizView, OrbitCamera (+9 more)

### Community 87 - "ShutterEffect"
Cohesion: 0.15
Nodes (12): ShutterEffect, .ALL, Burst, Closed, Lightning, Open, Pulse, RampDown (+4 more)

### Community 88 - "devices.rs"
Cohesion: 0.08
Nodes (21): ARTNET_KEY, DeviceOutput, DmxDevice, Driver, ArtNet, EnttecPro, OpenDmx, Sacn (+13 more)

### Community 89 - "profile.rs"
Cohesion: 0.09
Nodes (19): beam_angle_order_gives_the_zoom_direction(), CATEGORIES, DMX_CONNECTORS, entity(), entity_text(), fixture_types_detect_kinds_and_keep_keys(), heads_of_a_mode_reach_the_fixture_type(), import_real_ofl_with_16bit_ranges() (+11 more)

### Community 90 - "engine.rs"
Cohesion: 0.13
Nodes (16): FadeState, In, Out, MAX_STEP_ADVANCES_PER_TICK, PAN_DEG_PER_S, RELEASE_DARK_MS, RELEASE_LIGHT_MS, SETTLE_MS (+8 more)

### Community 92 - "app.js"
Cohesion: 0.06
Nodes (82): alpha(), api(), applyTheme(), askPin(), buildTabs(), clamp(), colorOf(), contain() (+74 more)

### Community 93 - "dialog.rs"
Cohesion: 0.11
Nodes (13): body(), Button, Dialog, DialogResult, FOOTER_H, FooterButton, HEADER_H, INPUT_H (+5 more)

### Community 94 - "ChannelKind"
Cohesion: 0.06
Nodes (26): ChannelKind, .ALL, Amber, Blue, ColorWheel, Control, Dimmer, Fan (+18 more)

### Community 95 - "textures.rs"
Cohesion: 0.13
Nodes (26): asphalt(), brick(), builtin(), builtins_are_seamless_and_decode(), carpet(), checker(), cobblestone(), concrete() (+18 more)

### Community 96 - "CapabilityKind"
Cohesion: 0.06
Nodes (30): CapabilityKind, .ALL, ColorIntensity, ColorPreset, ColorTemperature, Effect, EffectSpeed, Focus (+22 more)

### Community 97 - "pdf.rs"
Cohesion: 0.12
Nodes (6): A4, deflate(), Font, MISSING, SYSTEM_INFO, write_font()

### Community 98 - "udmx.rs"
Cohesion: 0.13
Nodes (16): CMD_SET_CHANNEL_RANGE, devices(), find(), FRAME, is_udmx(), key_of(), KEY_PREFIX, list() (+8 more)

### Community 99 - "fx/mapping.rs"
Cohesion: 0.15
Nodes (11): dragging_a_side_leaves_the_opposite_one(), every_preset_gives_colors(), glyph(), local_inside_and_outside(), MappingFx, mix(), smooth(), text_level() (+3 more)

### Community 100 - "audio_triggers.rs"
Cohesion: 0.12
Nodes (12): compute(), env_key(), EnvState, Failed, Loading, Ready, fire(), is_fader() (+4 more)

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
Cohesion: 0.16
Nodes (22): paint_pad(), height_bar_only_with_a_target_and_room(), content_rect(), current_target(), current_target_id(), fader_parts(), field_pos(), H_VALUE_W (+14 more)

### Community 106 - "stream_deck/tests.rs"
Cohesion: 0.17
Nodes (14): button(), draw_keys(), every_key_and_strip_part_gets_a_picture(), fired(), key_triggers_like_a_touch_button(), lock_blocks_presses_but_not_releases(), long_press_waits(), looks_change_with_the_state_only() (+6 more)

### Community 107 - "crash.rs"
Cohesion: 0.18
Nodes (11): arm(), Armed, civil(), emergency_save(), install(), log_file(), marker_file(), MAX_LOG (+3 more)

### Community 108 - "Placement"
Cohesion: 0.20
Nodes (15): core_direction_matches_visualizer(), hanging_moving_head_directions(), angles(), Calibration, CalPoint, finds_position_and_rotation_from_four_marks(), fit(), Head (+7 more)

### Community 109 - "model.rs"
Cohesion: 0.11
Nodes (7): load_file(), B64, b64_encode(), Model, ModelPart, part_roundtrip_through_json(), Texture

### Community 110 - "Theme"
Cohesion: 0.03
Nodes (58): Theme, .ALL, Contrast, Daylight, Ember, Midnight, Night, Paper (+50 more)

### Community 111 - "Changelog"
Cohesion: 0.12
Nodes (15): Added, Added, Added, Added, Changed, Changed, Changelog, Fixed (+7 more)

### Community 112 - "duration"
Cohesion: 0.13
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

### Community 116 - "ProgrammerMode"
Cohesion: 0.08
Nodes (6): Layer, Live, Programmer, lerp(), PlayingScene, ChannelRef

### Community 117 - "Object"
Cohesion: 0.14
Nodes (15): axes(), Face, FaceDrag, faces(), hit(), MIN_LEN, paint(), SIZE (+7 more)

### Community 119 - "Scene"
Cohesion: 0.08
Nodes (15): BankScope, All, Bank, Banks, Off, OutsideBank, duplicate_zone_copies_scenes_behind_original(), free_scenes_get_a_bank() (+7 more)

### Community 120 - "osc.rs"
Cohesion: 0.18
Nodes (17): decoded(), names_that_cannot_be_addresses_are_skipped(), cmd(), decode(), decode_into(), decodes_messages_and_bundles(), message(), OscArg (+9 more)

### Community 121 - "convert.rs"
Cohesion: 0.14
Nodes (26): angle_range(), capabilities(), channel_kind(), convert_fixture(), default_value(), degrees(), fine_aliases(), Lookup (+18 more)

### Community 122 - "feedback.rs"
Cohesion: 0.13
Nodes (19): diff(), FeedbackStatus, BadTarget, Error, NoTarget, Off, Sending, flag() (+11 more)

### Community 123 - "StreamDecks"
Cohesion: 0.23
Nodes (8): close_all(), device_thread(), Entry, locked(), scan_loop(), Shared, Unit, update_entries()

### Community 124 - "mcp.rs"
Cohesion: 0.13
Nodes (13): bridge_command(), installed_bridge(), McpLink, McpStatus, Error, Off, Running, VizJob (+5 more)

### Community 125 - "OutputKind"
Cohesion: 0.29
Nodes (4): OutputKind, .ALL, Devices, Simulation

### Community 126 - "Clip"
Cohesion: 0.12
Nodes (10): Clip, ClipContent, Audio, Group, Obs, Scene, Video, level_points_shape_the_course() (+2 more)

### Community 127 - "plan"
Cohesion: 0.29
Nodes (7): plan, publishing, tag, tag-flag, env, outputs, runs-on

### Community 128 - "streamdeck/tests.rs"
Cohesion: 0.17
Nodes (15): chunks(), encode_image(), key_reports(), lo_hi(), strip_reports(), corner(), device_loop_sends_the_newest_image_and_reports_the_loss(), dials_and_swipes() (+7 more)

### Community 129 - "Command"
Cohesion: 0.15
Nodes (14): Command, Bank, BankStep, Blackout, Master, Refresh, SceneFlash, SceneGo (+6 more)

### Community 130 - "global.rs"
Cohesion: 0.25
Nodes (14): apply(), button(), fader(), hidden_tracking_follow_works(), Input, Press, Value, programmer() (+6 more)

### Community 131 - "super"
Cohesion: 0.27
Nodes (3): glyph(), LIBRARY, paint()

### Community 132 - "CurveShape"
Cohesion: 0.14
Nodes (13): CurveShape, .ALL, Custom, InverseRamp, Pulse, Ramp, Random, Sine (+5 more)

### Community 133 - "Profile"
Cohesion: 0.10
Nodes (13): AppProfiles, add_head(), current(), distributed(), fit(), grid(), MAX_SIDE, super::ProfileBuilder (+5 more)

### Community 134 - "ui_tests.rs"
Cohesion: 0.27
Nodes (8): Desk, dial_follows_the_mouse(), find(), keys_trigger_when_not_editing(), page_is_added_filled_and_arranged(), page_is_offered_in_the_web_remote_by_a_switch(), page_key_changes_the_page_shown(), SIZE

### Community 135 - "MoveFx"
Cohesion: 0.23
Nodes (4): apply(), circle_goes_round(), local_roundtrip(), MoveFx

### Community 136 - "patch_grid.rs"
Cohesion: 0.09
Nodes (16): View, SetupView, CELL_H_MAX, CELL_H_MIN, clip(), COLUMNS, Drag, GridMode (+8 more)

### Community 137 - "i18n/mod.rs"
Cohesion: 0.13
Nodes (9): all_texts_translated(), DE, Lang, .ALL, De, En, tr!, set_lang() (+1 more)

### Community 138 - "mcp/src/venue.rs"
Cohesion: 0.43
Nodes (11): add_object(), add_truss_and_hang_fixture(), apply_object(), delete_objects(), get_venue(), num(), object_json(), place_fixtures() (+3 more)

### Community 139 - "media.rs"
Cohesion: 0.08
Nodes (25): add_block_menu(), AddBlock, Audio, Obs, ObsSettings, Video, default_media_track(), free_media_track() (+17 more)

### Community 140 - "fx_ui.rs"
Cohesion: 0.09
Nodes (41): Id, canvas_swatches(), color_swatches(), swatches(), swatches_row(), wheel_notches(), color_fx_ui(), edit_colors() (+33 more)

### Community 141 - ".update"
Cohesion: 0.19
Nodes (11): media_action(), media_settings(), names(), open(), read_json(), run(), seek(), send_json() (+3 more)

### Community 142 - "enttec_pro.rs"
Cohesion: 0.15
Nodes (11): END, FRAME, KEY_PREFIX, LABEL_SEND_DMX, message(), message_layout(), MESSAGE_LEN, RETRY (+3 more)

### Community 143 - "Kind"
Cohesion: 0.18
Nodes (6): Kind, Added, Changed, Fixed, Other, Removed

### Community 144 - "t"
Cohesion: 0.06
Nodes (41): moved_out(), programmer_rail(), t(), Mapper, channel_label(), combo(), hint(), LIST_H (+33 more)

### Community 145 - "paint_clip"
Cohesion: 0.22
Nodes (12): HeaderAction, Delete, Duplicate, ExpandAll, Insert, Toggle, paint_bands(), paint_beats() (+4 more)

### Community 146 - "autosave.rs"
Cohesion: 0.19
Nodes (6): AutoSave, autosave_only_when_due_dirty_and_saved_before(), now_secs(), off(), RECOVERY_EVERY, without_folder_nothing_pending()

### Community 147 - "IconButton"
Cohesion: 0.14
Nodes (4): ICON_FAMILY, ICON_FILL_FAMILY, IconButton, paint_alert()

### Community 148 - "Function"
Cohesion: 0.10
Nodes (19): Function, .ALL, Cells, Color, Focus, Fog, Gobo, Intensity (+11 more)

### Community 149 - "app/src/profiles.rs"
Cohesion: 0.26
Nodes (9): delete(), file(), load_all(), load_user(), save(), sort(), sort_user(), today() (+1 more)

### Community 151 - "gltf_import.rs"
Cohesion: 0.14
Nodes (9): linear_to_srgb(), load(), loads_base_color_texture(), loads_embedded_triangle_with_node_transform(), MAX_TRIANGLES, percent_decode(), RawPart, smooth_normals() (+1 more)

### Community 152 - "AudioPlayer"
Cohesion: 0.13
Nodes (8): AudioPlayer, fader_pickup_after_reset(), has_audio(), mute_and_fade(), WaveState, Failed, Loading, Ready

### Community 153 - "SlotKind"
Cohesion: 0.21
Nodes (7): SlotKind, .ALL, Color, Frost, Gobo, Open, Prism

### Community 154 - "updater.rs"
Cohesion: 0.14
Nodes (12): release_notes(), run_updater(), Updater, UpdateState, Available, Checking, Error, Idle (+4 more)

### Community 155 - "FontId"
Cohesion: 0.17
Nodes (4): Doc<'a>, font_name(), FontId, caption()

### Community 156 - ".push"
Cohesion: 0.18
Nodes (10): Analyzer, Biquad, Envelope, envelope_filters_band(), FilterKind, Band, High, Low (+2 more)

### Community 157 - "streamdeck.rs"
Cohesion: 0.17
Nodes (18): brightness_report(), changes(), feature(), Inputs, JPEG_QUALITY, key_of(), list(), logo_report() (+10 more)

### Community 158 - "file_dialog.rs"
Cohesion: 0.19
Nodes (6): Pending, Purpose, ImportScenes, OpenShow, SaveShowAs, SHOW_EXT

### Community 160 - "varispeed.rs"
Cohesion: 0.22
Nodes (9): a_tone_stays_a_clean_tone(), changing_the_speed_makes_no_jump(), Control, ends_and_starts_later(), HZ, normal_speed_changes_nothing(), position_is_the_place_in_the_file_at_any_speed(), ramp() (+1 more)

### Community 161 - "outline.rs"
Cohesion: 0.09
Nodes (25): drag_row(), DragFixtures, DragObjects, FixtureSort, Address, Name, move_objects(), moving_into_rotated_group_keeps_world_place() (+17 more)

### Community 162 - "app/src/obs.rs"
Cohesion: 0.16
Nodes (7): auth_matches_obs_websocket_example(), auth_response(), b64(), DRIFT_MS, Link, PRELOAD_MS, SETTLE

### Community 163 - "ChannelDef"
Cohesion: 0.07
Nodes (27): range_title(), block(), color_of(), GAP, grid(), HEAD_H, release_menu(), SECTION_W (+19 more)

### Community 164 - "ev2.rs"
Cohesion: 0.19
Nodes (12): Missing, argb(), DEFAULT_TRUSS_LEN, Ev2Fixture, Ev2Import, import(), imports_geometry_and_fixtures(), node() (+4 more)

### Community 165 - "Problem"
Cohesion: 0.14
Nodes (20): problem_text(), Problem, DuplicateChannel, DuplicateInMode, DuplicateMode, EmptyChannelName, EmptyMode, EmptyModeName (+12 more)

### Community 166 - "server.rs"
Cohesion: 0.19
Nodes (7): bridge_forwards_to_server(), header(), http_roundtrip(), McpServer, origin_ok(), post(), serve()

### Community 167 - "mcp.rs"
Cohesion: 0.26
Nodes (11): Host, call_tool(), error(), handle(), handle_one(), host(), initialize(), initialize_and_list() (+3 more)

### Community 169 - "stream_deck/look.rs"
Cohesion: 0.20
Nodes (9): fitted(), KeyLook, paint_dial(), paint_key(), paint_page_name(), rgb(), ImageFit, Fill (+1 more)

### Community 170 - "Snapshot"
Cohesion: 0.29
Nodes (6): following_is_no_undo_step(), History, LIMIT, live_values_are_undoable(), Snapshot, undo_redo_roundtrip()

### Community 171 - "AudioGrid"
Cohesion: 0.19
Nodes (5): audio_segment(), AudioAnalysis, AudioGrid, AudioSegment, grid_helpers()

### Community 172 - "EffectKind"
Cohesion: 0.14
Nodes (13): EffectKind, .ALL, ChaserFx, ColorFx, ColorMappings, CurveFx, Mappings, MoveFx (+5 more)

### Community 173 - "midi.rs"
Cohesion: 0.20
Nodes (4): MidiEvent, MidiHub, parse(), parses_note_and_cc()

### Community 174 - "README.md"
Cohesion: 0.22
Nodes (7): Build from source, DMX interfaces, Documentation, Features, Install, License, Screenshots

### Community 176 - "tools.rs"
Cohesion: 0.25
Nodes (25): add_clips(), add_effect(), add_fixtures(), apply_clip_fields(), call(), changed_scene(), create_scene(), create_super_scene() (+17 more)

### Community 177 - "stage_editor.rs"
Cohesion: 0.13
Nodes (12): CanvasMode, Edit, Select, StageCanvas, Arrange, AlignH, AlignV, Grid (+4 more)

### Community 179 - "ClipAction"
Cohesion: 0.12
Nodes (17): ClipAction, ApplyGrid, Copy, Cut, Delete, Duplicate, EditScene, Grid (+9 more)

### Community 180 - ".marker_lane"
Cohesion: 0.15
Nodes (8): FLAG_W, MARKER_H, marker_label(), marker_lane_h(), MarkerUi, PASSED_MS, RENAME_W, TimelineView

### Community 181 - "src/wheel.rs"
Cohesion: 0.18
Nodes (10): ChannelRange, finds_the_same_position_on_another_wheel(), matching_range(), MIN_RAINBOW, MIN_SWEEP, RangeUse, Slot, Sweep (+2 more)

### Community 182 - "fixture_settings.rs"
Cohesion: 0.18
Nodes (10): Quick, quick_action(), Center, Off, On, body(), caption(), FixtureSettings (+2 more)

### Community 183 - "scene_props.rs"
Cohesion: 0.06
Nodes (45): time_field(), advanced(), banks_of(), pick_tile(), Picker, picker_window(), PickTarget, Jump (+37 more)

### Community 184 - "send"
Cohesion: 0.19
Nodes (11): Activity, Link, run(), send(), Status, Connected, Connecting, Error (+3 more)

### Community 185 - "Source"
Cohesion: 0.16
Nodes (5): cubic(), Varispeed<S>, Source, Ofl, Qlc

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
Cohesion: 0.18
Nodes (8): bar_row(), color(), edit(), LABEL_W, LIST_W, RoomMap, TrackingView, Tracker

### Community 191 - "PlanShape"
Cohesion: 0.20
Nodes (8): PlanShape, .ALL, BarHorizontal, BarVertical, Effect, Matrix, Round, Square

### Community 192 - ".camera_points"
Cohesion: 0.24
Nodes (6): chip(), divider(), level(), point_chip(), point_width(), VizView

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

### Community 200 - "run_device"
Cohesion: 0.20
Nodes (5): hidapi::HidDevice, Port, run_device(), send_next(), Fake

### Community 201 - "Capability"
Cohesion: 0.15
Nodes (8): add_range_until_every_value_is_used(), cap_for_kind(), Capability, last_matching(), normalize_repairs_gaps(), ProfileChannel, ranges(), ranges_always_cover_0_to_255()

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

### Community 207 - "TouchItem"
Cohesion: 0.15
Nodes (14): turn_dial(), display_label(), item_target(), mapping_of(), button_on(), ButtonStyle, .ALL, Image (+6 more)

### Community 208 - "Fader"
Cohesion: 0.15
Nodes (14): DOT_H, FADER_W, FaderEvent, Changed, None, Release, ToggleFx, fine_mark() (+6 more)

### Community 209 - "Fader"
Cohesion: 0.19
Nodes (4): Fader, FaderRange, fader_ranges(), range_label()

### Community 210 - "Stream Deck"
Cohesion: 0.22
Nodes (9): Devices, Dials, For developers, Good to know, Look of the keys, Pages, Setting up, Stream Deck (+1 more)

### Community 211 - "qlc-bundle.rs"
Cohesion: 0.24
Nodes (8): git(), main(), run(), dedupe_keys(), git(), main(), qxf_files(), run()

### Community 212 - "hid.rs"
Cohesion: 0.43
Nodes (3): HID, lock(), with()

### Community 213 - "Event"
Cohesion: 0.25
Nodes (8): Event, Connected, DialPress, DialTurn, Gone, Key, Sensor, Swipe

### Community 214 - "Discord"
Cohesion: 0.27
Nodes (4): Discord, long_text_is_cut(), shorten(), show_name_only_when_allowed()

### Community 215 - "bridge.rs"
Cohesion: 0.36
Nodes (5): dechunk(), error_for(), forward(), not_running_gives_error_with_id(), run()

### Community 216 - "UpdateBadge"
Cohesion: 0.29
Nodes (7): UpdateBadge, Available, Busy, Error, Installed, InstallerStarted, None

### Community 217 - "GroupMember"
Cohesion: 0.22
Nodes (4): GroupMember, members_length(), SceneGroup, Show

### Community 218 - "Mesh"
Cohesion: 0.37
Nodes (9): cone(), cube(), cylinder(), Mesh, meshes_are_valid(), plane(), truss(), tube() (+1 more)

### Community 219 - "DeckInfo"
Cohesion: 0.33
Nodes (5): DeckInfo, DeckState, Connected, Error, Found

### Community 220 - "blocks.rs"
Cohesion: 0.24
Nodes (8): toggle(), choice(), mixed_row(), multi_block_props(), prepare_props(), selected_blocks(), set_all(), Shared

### Community 221 - "lock.rs"
Cohesion: 0.31
Nodes (7): digest(), hash_and_verify(), hash_password(), hex(), MASTER, unlocks(), verify()

### Community 222 - "Mounting"
Cohesion: 0.40
Nodes (5): Mounting, Half, Left, Swapped, Upright

### Community 223 - "Deserialize"
Cohesion: 0.09
Nodes (14): APC_MK2_PALETTE, palette_lookup(), bx(), find_box(), mp4_duration_ms(), reads_mp4_length(), VideoOutput, Browser (+6 more)

### Community 224 - "show.rs"
Cohesion: 0.10
Nodes (26): address_map_marks_ranges(), aim_moving_head_respects_limits(), FixtureLimits, groups_follow_fixture_removal(), json_roundtrip(), LEGACY_UNIVERSES, id_type!, MAX_UNIVERSES (+18 more)

### Community 225 - "Category"
Cohesion: 0.22
Nodes (9): Category, All, Beam, Color, Dimmer, Gobo, .ITEMS, Other (+1 more)

### Community 226 - "Protocol"
Cohesion: 0.50
Nodes (4): Protocol, Main, Mini, Original

### Community 227 - "StreamDecks"
Cohesion: 0.22
Nodes (5): Pending, StreamDecks, Target, Key, Strip

### Community 229 - "palettes.rs"
Cohesion: 0.57
Nodes (6): builtin(), load_user(), named(), NamedPalette, path(), save_user()

### Community 230 - "ProgrammerMode"
Cohesion: 0.29
Nodes (6): ProgrammerMode, Blind, Edit, Live, items_mode(), mode_switch()

### Community 231 - "look.rs"
Cohesion: 0.23
Nodes (16): color_wheel_gets_nearest_slot(), is_color(), Look, LookTarget, Channel, VirtualDimmer, nearest_slot(), position_in_degrees() (+8 more)

### Community 232 - "announce"
Cohesion: 0.25
Nodes (9): env, if, needs, runs-on, env, env, BUILD_MANIFEST_NAME, GH_TOKEN (+1 more)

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
Cohesion: 0.17
Nodes (8): DeckState, Empty, Ended, Fading, Paused, Playing, Ready, PadRt

### Community 240 - "pointer"
Cohesion: 0.67
Nodes (3): hovering(), os_cursor(), pointer()

### Community 241 - "video_out.rs"
Cohesion: 0.12
Nodes (18): CHUNK, DEFAULT_PORT, get(), header(), host_ok(), lock(), media_id(), mime() (+10 more)

### Community 243 - "arc"
Cohesion: 0.25
Nodes (3): ICON_PNG, texture(), window_icon()

### Community 244 - "Value"
Cohesion: 0.39
Nodes (7): handshake_and_activity(), Link<S>, read_frame(), read_reply(), ready(), refusals_are_errors(), write_frame()

### Community 245 - "v1.7.0 - 2026-11-30"
Cohesion: 0.50
Nodes (4): Added, Changed, Fixed, v1.7.0 - 2026-11-30

### Community 246 - "super"
Cohesion: 0.20
Nodes (6): on_switches(), roundtrip(), switch_value(), SWITCHES, addresses_are_one_based(), UNIVERSE_SIZE

### Community 247 - "Kind"
Cohesion: 0.29
Nodes (7): Kind, Bar, Blinder, Fog, Laser, Moving, Par

### Community 248 - "plain"
Cohesion: 0.38
Nodes (8): cells(), Column, columns(), plain(), Style, Table, PatchRow, Doc

### Community 249 - "Fake"
Cohesion: 0.25
Nodes (3): Fake, open_pipe(), Cursor

### Community 250 - "Speed"
Cohesion: 0.25
Nodes (4): EaseScope, Cycle, Leg, Speed

### Community 251 - "Prepare"
Cohesion: 0.18
Nodes (4): drop_hint(), media_role(), paint_lead(), Prepare

### Community 252 - "Target"
Cohesion: 0.40
Nodes (5): Target, Channel, Converted, Dropped, VirtualDimmer

### Community 253 - "ok"
Cohesion: 0.33
Nodes (11): failed_add_effect_leaves_scene_unchanged(), failed_super_scene_leaves_nothing(), full_workflow(), helpful_errors(), host(), import_scenes_from_a_file(), obs_action_clips(), ok() (+3 more)

### Community 256 - "FadeCurve"
Cohesion: 0.22
Nodes (6): FadeCurve, .ALL, FastSlow, Linear, SlowFast, Smooth

### Community 257 - "with"
Cohesion: 0.29
Nodes (7): with, merge-multiple, name, path, pattern, persist-credentials, submodules

### Community 258 - "v1.8.0 - 2026-12-09"
Cohesion: 0.50
Nodes (4): Added, Changed, Fixed, v1.8.0 - 2026-12-09

### Community 259 - "step"
Cohesion: 0.43
Nodes (5): cv(), demo_is_valid(), demo_show(), empty_show(), ensure_builtin_types()

### Community 260 - "ChaserPreset"
Cohesion: 0.25
Nodes (7): ChaserPreset, .ALL, Fill, Inward, Outward, Random, Single

### Community 261 - "TriggerBand"
Cohesion: 0.25
Nodes (5): TriggerBand, .ALL, High, Low, Mid

### Community 262 - "Status"
Cohesion: 0.33
Nodes (6): Shared, Status, Connected, Connecting, Failed, Off

### Community 263 - "Layer"
Cohesion: 0.33
Nodes (4): Layer, .ALL, Blend, Cover

### Community 264 - "ObsAction"
Cohesion: 0.50
Nodes (4): fire(), ObsAction, Scene, Source

### Community 266 - "MatchRule"
Cohesion: 0.50
Nodes (4): MatchRule, Address, Name, NameRemapped

### Community 267 - "SceneKind"
Cohesion: 0.50
Nodes (4): SceneKind, Fx, Static, Super

### Community 268 - "OutlineTab"
Cohesion: 0.67
Nodes (3): OutlineTab, Fixtures, Objects

### Community 272 - "measure.rs"
Cohesion: 0.26
Nodes (4): End, Measure, snap_points(), SNAP_PX

### Community 276 - "mcp/src/profiles.rs"
Cohesion: 0.17
Nodes (11): DEFAULT_PORT, MemoryProfiles, ProfileStore, create_list_update_delete(), delete(), format(), get(), list() (+3 more)

### Community 348 - "views/touch.rs"
Cohesion: 0.06
Nodes (40): section_header(), pad_look_rows(), add_tile(), COLORS, Drag, drag_in_field(), Move, Resize (+32 more)

## Knowledge Gaps
- **760 isolated node(s):** `Update`, `Loading`, `Loading`, `Failed`, `Added` (+755 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1963 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **25 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Engine` connect `ChannelRef` to `library_panel.rs`, `global.rs`, `programmer.rs`, `ui_tests.rs`, `tools.rs`, `patch_grid.rs`, `replace_dialog.rs`, `mcp/src/venue.rs`, `.update`, `t`, `mcp/src/profiles.rs`, `DmxFrame`, `AudioPlayer`, `rig.rs`, `tests.rs`, `audio_trigger_ui.rs`, `timeline/tests.rs`, `app/src/obs.rs`, `ChannelDef`, `t`, `runtime.rs`, `mcp.rs`, `FixtureAction`, `scene_grid.rs`, `Snapshot`, `.end_frame`, `Calibrate`, `replace.rs`, `DmxCraftApp`, `settings_window.rs`, `tools.rs`, `remote/mod.rs`, `.marker_lane`, `fixture_settings.rs`, `sync/mod.rs`, `scene_props.rs`, `src/heads.rs`, `stage.rs`, `color_picker.rs`, `Sync`, `control/timeline.rs`, `stream_deck.rs`, `.feedback`, `app/src/audio.rs`, `stage_canvas.rs`, `Show`, `Obs`, `viz/mod.rs`, `TouchItem`, `timecode.rs`, `scene_import.rs`, `Shuffle`, `app.rs`, `engine.rs`, `views/touch.rs`, `show.rs`, `audio_triggers.rs`, `paint_item`, `stream_deck/tests.rs`, `crash.rs`, `Theme`, `duration`, `ProgrammerMode`, `core/src/lib.rs`, `feedback.rs`, `mcp.rs`?**
  _High betweenness centrality (0.119) - this node is a cross-community bridge._
- **Are the 253 inferred relationships involving `t()` (e.g. with `.apply_menu()` and `.autosave_tick()`) actually correct?**
  _`t()` has 253 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Update`, `Loading`, `Loading` to the rest of the system?**
  _760 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `SoundPlayer` be split into smaller, more focused modules?**
  _Cohesion score 0.1310483870967742 - nodes in this community are weakly interconnected._
- **Why does `t()` connect `t` to `library_panel.rs`, `discord.rs`, `programmer.rs`, `Profile`, `patch_grid.rs`, `i18n/mod.rs`, `replace_dialog.rs`, `media.rs`, `fx_ui.rs`, `.pads_ui`, `viz/library.rs`, `measure.rs`, `paint_clip`, `props.rs`, `changelog.rs`, `app/src/profiles.rs`, `audio_trigger_ui.rs`, `file_dialog.rs`, `missing_audio.rs`, `outline.rs`, `ChannelDef`, `t`, `FixtureAction`, `scene_grid.rs`, `Calibrate`, `.end_frame`, `deck.rs`, `DmxCraftApp`, `settings_window.rs`, `stage_editor.rs`, `.marker_lane`, `fixture_settings.rs`, `scene_props.rs`, `stage.rs`, `color_picker.rs`, `.camera_points`, `control/timeline.rs`, `stage_canvas.rs`, `titlebar.rs`, `viz/mod.rs`, `TouchItem`, `Fader`, `Fader`, `scene_import.rs`, `app.rs`, `Discord`, `OrbitCamera`, `blocks.rs`, `dialog.rs`, `views/touch.rs`, `textures.rs`, `palettes.rs`, `status.rs`, `layout.rs`, `ProgrammerMode`, `paint_item`, `model.rs`, `Theme`, `snap.rs`, `Designed`, `patch_export.rs`, `plain`, `Prepare`?**
  _High betweenness centrality (0.088) - this node is a cross-community bridge._
- **Should `library_panel.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.10416666666666667 - nodes in this community are weakly interconnected._
- **Why does `Show` connect `Show` to `step`, `import.rs`, `programmer.rs`, `tools.rs`, `MoveFx`, `patch_grid.rs`, `replace_dialog.rs`, `fx.rs`, `media.rs`, `ChannelRef`, `FxPreview`, `.update`, `t`, `measure.rs`, `autosave.rs`, `Mapping`, `rig.rs`, `tests.rs`, `ofl/src/lib.rs`, `missing_audio.rs`, `timeline/tests.rs`, `app/src/obs.rs`, `runtime.rs`, `FixtureAction`, `stream_deck/look.rs`, `Snapshot`, `.end_frame`, `scene_grid.rs`, `deck.rs`, `replace.rs`, `DmxCraftApp`, `tools.rs`, `stage_editor.rs`, `replace/tests.rs`, `remote/mod.rs`, `src/touch.rs`, `fixture_settings.rs`, `sync/mod.rs`, `scene_props.rs`, `src/heads.rs`, `props.rs`, `color_picker.rs`, `Scene`, `plan_replace`, `stream_deck.rs`, `stage_canvas.rs`, `feature.rs`, `motion.rs`, `viz/mod.rs`, `TouchItem`, `theme.rs`, `SoundBoard`, `timecode.rs`, `scene_import.rs`, `app.rs`, `OrbitCamera`, `Scene`, `GroupMember`, `engine.rs`, `views/touch.rs`, `Deserialize`, `show.rs`, `layout.rs`, `paint_item`, `stream_deck/tests.rs`, `Placement`, `duration`, `snap.rs`, `patch_export.rs`, `ProgrammerMode`, `Object`, `core/src/lib.rs`, `Kind`?**
  _High betweenness centrality (0.085) - this node is a cross-community bridge._