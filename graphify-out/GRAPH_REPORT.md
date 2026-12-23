# Graph Report - DmxCraft  (2026-12-23)

## Corpus Check
- 225 files · ~461,252 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 22 file(s) not represented in the graph (top: (none) 5, .ttf 4, .ico 2)

## Summary
- 6521 nodes · 16969 edges · 263 communities (239 shown, 24 thin omitted)
- Extraction: 96% EXTRACTED · 4% INFERRED · 0% AMBIGUOUS · INFERRED: 754 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `45399949`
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
- changelog.rs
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
- updater.rs
- DMXCraft – UI guidelines
- system_fonts.rs
- FixtureAction
- scene_grid.rs
- replace.rs
- Control
- deck.rs
- viz/render.rs
- DMXCraft – notes for AI assistants
- DmxCraftApp
- Settings
- replace/tests.rs
- i18n/mod.rs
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
- Profile
- Shuffle
- .ui
- assist.rs
- ShutterEffect
- devices.rs
- profile.rs
- engine.rs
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
- OutputKind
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
- Kind
- EffectKind
- Clip
- MapPreset
- .paint
- Function
- app/src/profiles.rs
- menu.rs
- StreamDecks
- Physics
- VizView
- updater.rs
- room_plan.rs
- fire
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
- outline.rs
- Keyboard and MIDI mapping
- AI assistant (MCP)
- 3D visualizer
- src/tracking.rs
- text_field
- PlanShape
- AudioPlayer
- wheels.rs
- SOUND tab
- super
- env
- OSC, tempo and timecode
- Mapper
- de.rs
- Fake
- Tab
- Dialog<'a>
- Touch surface
- Discord status
- gltf_import.rs
- build-local-artifacts
- TouchItem
- OrbitCamera
- fader.rs
- Stream Deck
- qlc-bundle.rs
- hid.rs
- Event
- measure.rs
- dip.rs
- UpdateBadge
- GroupMember
- .show
- src/wheel.rs
- MenuItem<'a>
- lock.rs
- Mounting
- super
- show.rs
- settings_window.rs
- Protocol
- ObsAction
- FooterButton<'a>
- Fader
- Pick
- look.rs
- announce
- ColorPreset
- plan.rs
- drag.rs
- release.ps1
- SlotKind
- desktop.rs
- .subgroup_bar
- pointer
- video_out.rs
- release-install.md
- ProfileChannel
- .show_items
- v1.7.0 - 2026-11-30
- TouchKind
- Driver
- Quality
- Effect
- Transform
- Chase
- SceneKind
- collect_values
- SettingsCx
- with
- v1.8.0 - 2026-12-09
- Grip
- Swatch
- mcp/src/profiles.rs
- views/touch.rs

## God Nodes (most connected - your core abstractions)
1. `Ui` - 365 edges
2. `Engine` - 320 edges
3. `t()` - 307 edges
4. `Show` - 273 edges
5. `AppState` - 165 edges
6. `Icon` - 125 edges
7. `ViewCtx` - 118 edges
8. `Timeline` - 102 edges
9. `ChannelKind` - 92 edges
10. `FixtureType` - 91 edges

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

## Communities (263 total, 24 thin omitted)

### Community 0 - "SoundPlayer"
Cohesion: 0.12
Nodes (3): SoundPlayer, SoundBoard, TouchImage

### Community 1 - "app.rs"
Cohesion: 0.10
Nodes (22): LibraryDrag, BuilderRequest, Edit, New, Open, Template, template(), builtin_types() (+14 more)

### Community 2 - "patch_grid.rs"
Cohesion: 0.07
Nodes (21): fixture_pos(), apply(), menu(), MenuPlace, Patch, Room, Stage, StageEditor (+13 more)

### Community 3 - "import.rs"
Cohesion: 0.10
Nodes (42): dot_shows_the_worst_state(), Item, address_wins_over_name_and_every_fixture_is_used_once(), by_name(), cv(), empty(), FixtureLink, FixtureMatch (+34 more)

### Community 4 - "stream_deck/render.rs"
Cohesion: 0.08
Nodes (20): KeyLook, arrange(), ATLAS_W, cut_out(), cut_out_skips_the_row_padding(), Done, GAP, IMAGE_PX (+12 more)

### Community 5 - "programmer.rs"
Cohesion: 0.10
Nodes (38): ProgrammerMode, Blind, Edit, Live, FADER_W, Category, All, Beam (+30 more)

### Community 6 - "tools.rs"
Cohesion: 0.08
Nodes (41): Prepare, any_obj(), apply_scene_fields(), base64(), boolean(), camera_schema(), clip_schema(), failed_add_effect_leaves_scene_unchanged() (+33 more)

### Community 7 - "steps"
Cohesion: 0.09
Nodes (22): env, CARGO_TERM_COLOR, jobs, test, os, name, on, pull_request (+14 more)

### Community 8 - "fx.rs"
Cohesion: 0.18
Nodes (25): all_presets_render_every_beam(), apply(), Beam, beams(), burst_width_widens_rings(), color_span(), ColorFx, fbm() (+17 more)

### Community 9 - "replace_dialog.rs"
Cohesion: 0.11
Nodes (17): dialog_keeps_its_size_and_replaces(), dim(), error_text(), function_row(), FUNCTION_W, locked_closes_the_dialog(), MAX_MOVES, Open (+9 more)

### Community 10 - "palettes.rs"
Cohesion: 0.57
Nodes (6): builtin(), load_user(), named(), NamedPalette, path(), save_user()

### Community 12 - "Control"
Cohesion: 0.05
Nodes (40): default_feedback(), add_find_and_json(), ButtonMode, Toggle, Value, Control, AudioFade, AudioMaster (+32 more)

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
Cohesion: 0.06
Nodes (34): fold_section(), ViewCtx, add_page(), add_deck_page(), grid_name(), new_page_menu(), VizView, apply_placement() (+26 more)

### Community 19 - "MenuAction"
Cohesion: 0.06
Nodes (36): audio_control(), AudioInfo, MenuAction, About, AudioFade, AudioMaster, AudioMute, CheckUpdates (+28 more)

### Community 20 - "autosave.rs"
Cohesion: 0.18
Nodes (7): AutoSave, autosave_only_when_due_dirty_and_saved_before(), now_secs(), off(), RECOVERY_EVERY, RecoveryInfo, without_folder_nothing_pending()

### Community 21 - "changelog.rs"
Cohesion: 0.14
Nodes (21): browser(), EMBEDDED, every_known_group_has_its_own_mark_and_color(), Group, group_title(), installed(), parse(), plain() (+13 more)

### Community 22 - "Icon"
Cohesion: 0.02
Nodes (86): Icon, AlignH, AlignV, ArrangeGrid, ArrangeRow, ArrowsH, Builder, Camera (+78 more)

### Community 23 - "core/src/audio.rs"
Cohesion: 0.08
Nodes (41): analyze(), Analyzer, bands_separate_kick_and_hats(), bassline_and_intro_keep_the_grid(), Biquad, BPM_MAX, BPM_MIN, detect_grid() (+33 more)

### Community 24 - "rig.rs"
Cohesion: 0.06
Nodes (41): fill(), panels_keep_their_size_when_the_window_is_minimized(), sizes(), SMALLEST, Steady, area(), Desk, fixtures_lie_where_they_hang() (+33 more)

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
Cohesion: 0.13
Nodes (10): aim_at_points_beam_to_target(), aiming_a_moving_head_inverts_its_direction(), IDENTITY, moving_head_aim(), moving_head_direction(), mul(), rotation(), rotation_order_x_then_y_then_z() (+2 more)

### Community 29 - "Note"
Cohesion: 0.05
Nodes (41): Note, .ALL, AmberFolded, AnglesClamped, AnglesKept, BrightnessToDimmer, CellsDropped, CellsRepeated (+33 more)

### Community 30 - "ofl/src/lib.rs"
Cohesion: 0.11
Nodes (16): OflError, Invalid, Json, Skip, best_match_finds_easy_view_names(), embedded_library_has_ofl_and_qlc(), embedded_library_loads(), EMBEDDED_OFL (+8 more)

### Community 31 - "missing_audio.rs"
Cohesion: 0.21
Nodes (12): AUDIO_EXT, CHECK_EVERY, file_name(), finds_missing_and_relinks_keeping_cut(), folder_search_matches_file_names(), index_folder(), missing_id(), MissingAudio (+4 more)

### Community 32 - "timeline/tests.rs"
Cohesion: 0.17
Nodes (18): a_video_next_to_music_gets_its_own_tracks(), a_video_without_playable_sound_says_so(), add_menu_with_obs_lists_scenes_and_sources_in_submenus(), add_menu_without_obs_offers_the_settings_instead_of_empty_lists(), blocks_and_the_play_position_snap_to_markers(), context_menus_add_rename_and_delete_markers(), double_click_renames_marker_and_track_with_the_whole_name_selected(), dragging_moves_a_marker_past_another_and_keeps_which_is_which() (+10 more)

### Community 33 - "dmxcraft"
Cohesion: 0.80
Nodes (5): dmxcraft, dmxcraft-core, dmxcraft-mcp, dmxcraft-ofl, dmxcraft-output

### Community 34 - "runtime.rs"
Cohesion: 0.16
Nodes (11): engine_keeps_running_without_device(), output_keeps_running_after_a_panic_elsewhere(), OutputStatus, Connecting, Error, Running, Stopped, RECONNECT_DELAY (+3 more)

### Community 36 - "t"
Cohesion: 0.04
Nodes (64): kind_color(), capability_fields(), card_row(), category_label(), check(), color_label(), FileJob, Export (+56 more)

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
Nodes (26): FixtureAction, AddToGroup, Copy, CopyLayout, Cut, Delete, Duplicate, InvertOrder (+18 more)

### Community 41 - "scene_grid.rs"
Cohesion: 0.07
Nodes (53): select_all(), programmer_values(), Action, Bank, Compact, CreateSuper, Delete, DuplicateScene (+45 more)

### Community 42 - "replace.rs"
Cohesion: 0.11
Nodes (28): channels_key(), range_element(), apply_replace(), apply_to_engine(), ChannelRow, count_controls(), Ctx, effect_lights() (+20 more)

### Community 43 - "Control"
Cohesion: 0.12
Nodes (36): alt_click(), button(), button_rect(), channel_name(), describe(), describe_mapping(), fader(), fader_channels() (+28 more)

### Community 44 - "deck.rs"
Cohesion: 0.11
Nodes (21): MK2, PLUS, arrow_keys_stay_on_the_grid(), bank_fills_the_free_keys_once(), BODY_PAD, deck_grid_of(), DIAL_H, Edit (+13 more)

### Community 45 - "viz/render.rs"
Cohesion: 0.06
Nodes (39): cone(), cube(), cylinder(), Mesh, meshes_are_valid(), plane(), truss(), tube() (+31 more)

### Community 46 - "DMXCraft – notes for AI assistants"
Cohesion: 0.40
Nodes (4): DMXCraft – notes for AI assistants, Orientation (save tokens), Rules, Structure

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
Nodes (51): addresses(), APP_JS, apply(), CLIENT_TIMEOUT, Cmd, Color, Press, Track (+43 more)

### Community 52 - "src/touch.rs"
Cohesion: 0.12
Nodes (15): deck_page_holds_one_element_per_key(), deck_pages_load_and_deleted_pages_leave_no_target(), DeckSlot, Dial, Key, images_are_pruned_and_old_integer_positions_load(), items_find_free_spots(), json_roundtrip_and_cleanup() (+7 more)

### Community 53 - "send_frame"
Cohesion: 0.10
Nodes (18): DmxDevice, Box<dyn serialport::SerialPort>, BREAK, DMX_BAUD, DmxLine, frame_is_break_mark_startcode_and_512_channels(), frame_over_pseudo_terminal(), FRAME_TIME (+10 more)

### Community 54 - "time_field.rs"
Cohesion: 0.13
Nodes (16): click_opens_a_number_for_typing(), COMPACT_W, dragging_still_counts_and_opens_nothing(), escape_leaves_the_value_alone(), FINE_STEP_MS, format(), MAX_MS, paint_unit() (+8 more)

### Community 55 - "sync/mod.rs"
Cohesion: 0.12
Nodes (16): FeedbackConfig, Config, DEFAULT_OSC_PORT, find_scene(), Info, LINK_PEER_TIMEOUT, Listener, osc_commands_drive_the_engine() (+8 more)

### Community 57 - "src/heads.rs"
Cohesion: 0.11
Nodes (27): a_layout_without_heads_turns_recognition_off(), bar(), blocks_are_found_between_master_channels(), channels_of_the_fixture_are_set_on_their_head(), detect_heads(), distribute_blocks(), FixtureType, grid_axes() (+19 more)

### Community 58 - "props.rs"
Cohesion: 0.10
Nodes (13): renumber(), duplicate_object(), load_file(), Environment, fixture_folders_are_exclusive(), FixtureFolder, hang_below_nearest_truss(), Material (+5 more)

### Community 59 - "network.rs"
Cohesion: 0.10
Nodes (25): ARTNET_KEY, SACN_KEY, artnet_arrives_at_the_destination(), ARTNET_BROADCAST, artnet_destination(), ARTNET_LEN, artnet_packet(), artnet_packet_layout() (+17 more)

### Community 60 - "DmxOutput"
Cohesion: 0.06
Nodes (10): DmxFrame, Engine, NullOutput, RecordingOutput, DmxOutput, OutputConfig, OutputError, NotFound (+2 more)

### Community 61 - "stage.rs"
Cohesion: 0.08
Nodes (33): CanvasMode, Edit, Select, click_selection(), copy_look(), fx_button(), GroupAction, AddSelection (+25 more)

### Community 63 - "scene_import.rs"
Cohesion: 0.08
Nodes (29): bank_row(), body(), DETAILS_H, INDENT, labels(), list(), MARK, Off (+21 more)

### Community 65 - "Scene"
Cohesion: 0.08
Nodes (27): Scene, audio_grid_sets_tempo_and_offset(), ClipContent, Audio, Group, Obs, Scene, Video (+19 more)

### Community 66 - "control/timeline.rs"
Cohesion: 0.06
Nodes (32): audio_marks(), AUDIO_TRACK_H, DEFAULT_CLIP_MS, Drag, FadeIn, FadeOut, Lead, Left (+24 more)

### Community 67 - "plan_replace"
Cohesion: 0.21
Nodes (7): context(), Layout<'a>, norm(), plan_replace(), rgb_channels(), to_u8(), Tx<'a>

### Community 68 - "steps"
Cohesion: 0.10
Nodes (19): jobs, msi, runs-on, steps, name, on, push, workflow_dispatch (+11 more)

### Community 69 - "deck.rs"
Cohesion: 0.10
Nodes (18): Decks, DIAL_FINE, DIAL_STEP, first_page(), fitting(), go_to(), grid_of(), Held (+10 more)

### Community 70 - "stage_canvas.rs"
Cohesion: 0.13
Nodes (19): AMBER, Camera, fit(), fixture_rect(), live_colors(), paint_effects(), paint_fixture(), paint_live_corner() (+11 more)

### Community 71 - "app/src/audio.rs"
Cohesion: 0.11
Nodes (19): a_slow_scene_does_not_make_the_music_jump(), analysis(), analyze_file(), cache_file(), DECLICK, decoder(), duration_ms(), has_sound() (+11 more)

### Community 72 - "Show"
Cohesion: 0.10
Nodes (12): HeadOf, Show, .VIRTUAL_DIMMER, Fixture, Group, PatchError, BadUniverse, OutOfRange (+4 more)

### Community 73 - "feature.rs"
Cohesion: 0.11
Nodes (21): apply_levels(), block(), chaser_levels(), ChaserFx, ChaserPreset, .ALL, Fill, Inward (+13 more)

### Community 74 - "titlebar.rs"
Cohesion: 0.18
Nodes (21): clip(), delete(), HEIGHT, k(), levels(), lock(), main_menu(), modifier() (+13 more)

### Community 75 - "Deserialize"
Cohesion: 0.18
Nodes (6): DeviceModel, .ALL, ApcMiniMk2, Generic, matching_output(), MidiDevice

### Community 76 - "motion.rs"
Cohesion: 0.06
Nodes (37): a_line_uses_the_whole_field(), along(), apply(), catmull(), circle_goes_round(), dist(), EaseScope, Cycle (+29 more)

### Community 77 - "Obs"
Cohesion: 0.16
Nodes (9): browser_mode_creates_the_browser_source_and_serves_the_page(), Catalog, connects_and_plays_video_block(), engine(), fake_obs(), Obs, VideoPlay, wait() (+1 more)

### Community 78 - "viz/mod.rs"
Cohesion: 0.11
Nodes (23): take(), AXIS_COLORS, decode_texture(), floor_plan(), FloorShape, Handles, hit_y(), model_tex_id() (+15 more)

### Community 79 - "theme.rs"
Cohesion: 0.05
Nodes (77): accent(), accent_dim(), accent_hover(), Active, apply(), BAND_HIGH, BAND_LOW, BAND_MID (+69 more)

### Community 80 - "SoundBoard"
Cohesion: 0.10
Nodes (12): Deck, DECKS, default_board_is_not_saved_and_old_shows_load(), file_name(), MIN_WIDTH, Pad, pad_grid_keeps_used_pads(), PAD_GRID_MAX (+4 more)

### Community 81 - "fx/mapping.rs"
Cohesion: 0.15
Nodes (11): dragging_a_side_leaves_the_opposite_one(), every_preset_gives_colors(), glyph(), local_inside_and_outside(), MappingFx, mix(), smooth(), text_level() (+3 more)

### Community 82 - "timecode.rs"
Cohesion: 0.11
Nodes (18): midi_timecode(), add_frames(), ARTNET_PORT, artnet_timecode(), CHASE_TOLERANCE_MS, Clock, clock_freewheels_and_holds(), DROPOUT (+10 more)

### Community 83 - "Profile"
Cohesion: 0.15
Nodes (9): AppProfiles, current(), distributed(), fit(), fine_names(), ModeHeads, Profile, ProfileMode (+1 more)

### Community 84 - "Shuffle"
Cohesion: 0.13
Nodes (5): Engine, PlayingScene, Random, Rng, Shuffle

### Community 85 - ".ui"
Cohesion: 0.10
Nodes (12): fmt_ms(), mark_clipboard(), FLAG_W, MARKER_H, marker_label(), marker_lane_h(), marker_times(), MarkerUi (+4 more)

### Community 86 - "assist.rs"
Cohesion: 0.21
Nodes (8): apply_camera(), camera_json(), camera_views_and_values(), find_point(), quality(), quality_key(), VizView, CameraPreset

### Community 87 - "ShutterEffect"
Cohesion: 0.15
Nodes (12): ShutterEffect, .ALL, Burst, Closed, Lightning, Open, Pulse, RampDown (+4 more)

### Community 88 - "devices.rs"
Cohesion: 0.12
Nodes (10): DeviceOutput, health_with(), list_devices(), missing_devices_are_reported_not_fatal(), network_outputs_are_always_listed(), NetworkConfig, open_without_assignment_fails_clearly(), run_worker() (+2 more)

### Community 89 - "profile.rs"
Cohesion: 0.09
Nodes (20): beam_angle_order_gives_the_zoom_direction(), CATEGORIES, DMX_CONNECTORS, entity(), entity_text(), fixture_types_detect_kinds_and_keep_keys(), heads_of_a_mode_reach_the_fixture_type(), import_real_ofl_with_16bit_ranges() (+12 more)

### Community 90 - "engine.rs"
Cohesion: 0.15
Nodes (13): FadeState, In, Out, MAX_STEP_ADVANCES_PER_TICK, PAN_DEG_PER_S, RELEASE_DARK_MS, RELEASE_LIGHT_MS, SETTLE_MS (+5 more)

### Community 92 - "app.js"
Cohesion: 0.06
Nodes (82): alpha(), api(), applyTheme(), askPin(), buildTabs(), clamp(), colorOf(), contain() (+74 more)

### Community 93 - "Sync"
Cohesion: 0.14
Nodes (11): artnet_timecode_arrives_over_udp(), listen(), ListenStatus, Error, Listening, Off, lock(), osc_arrives_over_udp() (+3 more)

### Community 94 - "ChannelKind"
Cohesion: 0.06
Nodes (28): FxPreview, ChannelKind, .ALL, Amber, Blue, ColorWheel, Control, Dimmer (+20 more)

### Community 95 - "textures.rs"
Cohesion: 0.13
Nodes (26): asphalt(), brick(), builtin(), builtins_are_seamless_and_decode(), carpet(), checker(), cobblestone(), concrete() (+18 more)

### Community 96 - "CapabilityKind"
Cohesion: 0.06
Nodes (32): cap_for_kind(), Capability, CapabilityKind, .ALL, ColorIntensity, ColorPreset, ColorTemperature, Effect (+24 more)

### Community 97 - "pdf.rs"
Cohesion: 0.08
Nodes (10): A4, deflate(), Doc<'a>, Font, font_name(), FontId, MISSING, SYSTEM_INFO (+2 more)

### Community 98 - "udmx.rs"
Cohesion: 0.13
Nodes (16): CMD_SET_CHANNEL_RANGE, devices(), find(), FRAME, is_udmx(), key_of(), KEY_PREFIX, list() (+8 more)

### Community 99 - "model.rs"
Cohesion: 0.10
Nodes (6): B64, b64_decode(), b64_encode(), Model, ModelPart, part_roundtrip_through_json()

### Community 100 - "audio_triggers.rs"
Cohesion: 0.10
Nodes (16): compute(), env_key(), EnvState, Failed, Loading, Ready, fire(), is_fader() (+8 more)

### Community 101 - "qxf.rs"
Cohesion: 0.24
Nodes (11): channel_def(), child(), convert_qxf(), converts_modes_and_kinds(), kind_from_group(), kind_from_preset(), qlc_physical(), qlc_ranges() (+3 more)

### Community 102 - "status.rs"
Cohesion: 0.20
Nodes (14): dot_color(), Link, LinkState, Idle, Ok, Problem, load_color(), LOAD_CRITICAL (+6 more)

### Community 103 - "layout.rs"
Cohesion: 0.11
Nodes (30): ACCENT, both_variants_render_as_pdf_with_several_pages(), builtin_font(), bundled_fonts_have_the_needed_characters(), cells(), Column, columns(), fit_widths() (+22 more)

### Community 104 - "file.rs"
Cohesion: 0.18
Nodes (11): boxed(), descriptor(), MAX_STSD, mp4(), other_and_damaged_files_are_read_as_they_are(), PREDEFINED_MP4, read(), sound_descriptions() (+3 more)

### Community 105 - "paint_item"
Cohesion: 0.11
Nodes (31): fitted(), paint_dial(), paint_key(), paint_page_name(), rgb(), height_bar_only_with_a_target_and_room(), content_rect(), current_target() (+23 more)

### Community 106 - "stream_deck/tests.rs"
Cohesion: 0.14
Nodes (17): button(), draw_keys(), every_key_and_strip_part_gets_a_picture(), fired(), key_triggers_like_a_touch_button(), lock_blocks_presses_but_not_releases(), long_press_waits(), looks_change_with_the_state_only() (+9 more)

### Community 107 - "app.rs"
Cohesion: 0.12
Nodes (13): block_input(), Changes, Installed, Update, edit_preview(), load_step(), LockDialog, OUTPUT_HZ (+5 more)

### Community 108 - "Placement"
Cohesion: 0.24
Nodes (14): core_direction_matches_visualizer(), hanging_moving_head_directions(), angles(), Calibration, CalPoint, finds_position_and_rotation_from_four_marks(), fit(), Head (+6 more)

### Community 109 - "widgets/wheel.rs"
Cohesion: 0.23
Nodes (6): HANDLE, label(), LABEL_H, SectionFader, SlotTile, VALUE_H

### Community 110 - "Theme"
Cohesion: 0.03
Nodes (52): color32(), Theme, .ALL, Contrast, Daylight, Ember, Midnight, Night (+44 more)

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
Cohesion: 0.19
Nodes (12): Designed, .FOOT, .HEADING_H, .MARGIN, .ROW_H, .TEXT, .TITLES_H, .TOP (+4 more)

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
Cohesion: 0.11
Nodes (3): LoopMode, Loop, Once

### Community 119 - "BankScope"
Cohesion: 0.08
Nodes (14): BankScope, All, Bank, Banks, Off, OutsideBank, duplicate_zone_copies_scenes_behind_original(), free_scenes_get_a_bank() (+6 more)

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
Cohesion: 0.13
Nodes (20): close_all(), DeckInfo, DeckState, Connected, Error, Found, device_thread(), Entry (+12 more)

### Community 124 - "mcp.rs"
Cohesion: 0.13
Nodes (13): bridge_command(), installed_bridge(), McpLink, McpStatus, Error, Off, Running, VizJob (+5 more)

### Community 125 - "OutputKind"
Cohesion: 0.29
Nodes (4): OutputKind, .ALL, Devices, Simulation

### Community 126 - "wheels.rs"
Cohesion: 0.10
Nodes (18): fader_ranges(), range_label(), range_title(), title(), ChannelDef, ChannelRange, open_value_takes_the_highest_open_range(), RangeEffect (+10 more)

### Community 127 - "plan"
Cohesion: 0.29
Nodes (7): plan, publishing, tag, tag-flag, env, outputs, runs-on

### Community 128 - "streamdeck/tests.rs"
Cohesion: 0.17
Nodes (15): chunks(), encode_image(), key_reports(), lo_hi(), strip_reports(), corner(), device_loop_sends_the_newest_image_and_reports_the_loss(), dials_and_swipes() (+7 more)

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
Cohesion: 0.27
Nodes (9): apply_trigger_pick(), trigger_cx(), trigger_ui(), TriggerAction, CancelPick, None, Pick, TriggerCx (+1 more)

### Community 136 - "blocks.rs"
Cohesion: 0.26
Nodes (7): choice(), mixed_row(), multi_block_props(), prepare_props(), selected_blocks(), set_all(), Shared

### Community 137 - "RoomMap"
Cohesion: 0.23
Nodes (3): edge_on(), RoomMap, surfaces_seen_from_the_edge_are_lines()

### Community 138 - "mcp/src/venue.rs"
Cohesion: 0.43
Nodes (11): add_object(), add_truss_and_hang_fixture(), apply_object(), delete_objects(), get_venue(), num(), object_json(), place_fixtures() (+3 more)

### Community 139 - "media.rs"
Cohesion: 0.08
Nodes (22): free_media_track(), TimelineView, has_audio(), add_audio(), add_audio_dialog(), add_video(), add_video_only(), add_video_sound() (+14 more)

### Community 140 - "fx_ui.rs"
Cohesion: 0.08
Nodes (46): Id, wheel_notches(), button(), color_fx_ui(), drag_step(), drag_value(), edit_colors(), label_row() (+38 more)

### Community 141 - "session"
Cohesion: 0.15
Nodes (11): Link, run(), session(), Shared, Status, Connected, Connecting, Failed (+3 more)

### Community 142 - "enttec_pro.rs"
Cohesion: 0.08
Nodes (15): ICON_PNG, texture(), window_icon(), addresses_are_one_based(), UNIVERSE_SIZE, END, FRAME, KEY_PREFIX (+7 more)

### Community 143 - "Kind"
Cohesion: 0.18
Nodes (6): Kind, Added, Changed, Fixed, Other, Removed

### Community 144 - "EffectKind"
Cohesion: 0.08
Nodes (20): cv(), demo_is_valid(), demo_show(), empty_show(), ensure_builtin_types(), ChannelValue, EffectKind, .ALL (+12 more)

### Community 145 - "Clip"
Cohesion: 0.10
Nodes (16): paint_bands(), paint_beats(), paint_clip(), paint_segments(), paint_triggers(), Clip, FadeCurve, .ALL (+8 more)

### Community 146 - "MapPreset"
Cohesion: 0.09
Nodes (22): default_palette(), MapPreset, .ALL, Bounce, Burst, Butterfly, Explosion, Fire (+14 more)

### Community 148 - "Function"
Cohesion: 0.14
Nodes (13): Function, .ALL, Cells, Color, Focus, Fog, Gobo, Intensity (+5 more)

### Community 149 - "app/src/profiles.rs"
Cohesion: 0.23
Nodes (10): delete(), file(), load_all(), load_user(), save(), sort(), sort_user(), today() (+2 more)

### Community 150 - "menu.rs"
Cohesion: 0.12
Nodes (11): begin(), context(), dropdown(), ICON_SLOT, item(), ITEM_H, MenuItem, MIN_W (+3 more)

### Community 151 - "StreamDecks"
Cohesion: 0.20
Nodes (5): Pending, StreamDecks, Target, Key, Strip

### Community 153 - "VizView"
Cohesion: 0.09
Nodes (16): DialogKind, ImportEv2, ImportModel, LoadTexture, LoadVenue, SaveVenue, Mode, Build (+8 more)

### Community 154 - "updater.rs"
Cohesion: 0.14
Nodes (12): release_notes(), run_updater(), Updater, UpdateState, Available, Checking, Error, Idle (+4 more)

### Community 155 - "room_plan.rs"
Cohesion: 0.25
Nodes (7): BOX, WORLD, available(), FIXTURE_M, place(), RoomPlan, ZOOM

### Community 156 - "fire"
Cohesion: 0.18
Nodes (17): bank_step_wraps(), channel_mapping_sets_live_value(), fire(), fixed_channels_work_without_selection(), group_set(), index_targets(), is_on(), mapping() (+9 more)

### Community 157 - "Model"
Cohesion: 0.18
Nodes (12): brightness_report(), feature(), hidapi::HidDevice, logo_report(), MAIN, Model, MODELS, Port (+4 more)

### Community 158 - "file_dialog.rs"
Cohesion: 0.19
Nodes (6): Pending, Purpose, ImportScenes, OpenShow, SaveShowAs, SHOW_EXT

### Community 160 - "varispeed.rs"
Cohesion: 0.07
Nodes (22): a_tone_stays_a_clean_tone(), changing_the_speed_makes_no_jump(), Control, cubic(), ends_and_starts_later(), HZ, normal_speed_changes_nothing(), position_is_the_place_in_the_file_at_any_speed() (+14 more)

### Community 161 - ".row"
Cohesion: 0.22
Nodes (14): DragObjects, Tree, TreeAction, Delete, Drop, Duplicate, GroupSelection, NewFolder (+6 more)

### Community 162 - "app/src/obs.rs"
Cohesion: 0.15
Nodes (14): auth_matches_obs_websocket_example(), auth_response(), b64(), DRIFT_MS, fire(), media_action(), media_settings(), names() (+6 more)

### Community 163 - "wheels_tests.rs"
Cohesion: 0.21
Nodes (10): a_section_fader_stays_within_its_section(), a_tile_sets_the_wheel_and_unused_ranges_are_left_out(), alt_click_makes_a_touch_button_in_the_color(), Desk, different_types_get_their_own_buttons(), sections_with_the_same_name_are_numbered(), spot(), apply_pick() (+2 more)

### Community 164 - "ev2.rs"
Cohesion: 0.11
Nodes (22): Missing, argb(), DEFAULT_TRUSS_LEN, Ev2Fixture, Ev2Import, import(), imports_geometry_and_fixtures(), node() (+14 more)

### Community 165 - "Problem"
Cohesion: 0.15
Nodes (19): Problem, DuplicateChannel, DuplicateInMode, DuplicateMode, EmptyChannelName, EmptyMode, EmptyModeName, Gap (+11 more)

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
Cohesion: 0.20
Nodes (4): MidiEvent, MidiHub, parse(), parses_note_and_cc()

### Community 174 - "README.md"
Cohesion: 0.22
Nodes (7): Build from source, DMX interfaces, Documentation, Features, Install, License, Screenshots

### Community 176 - "tools.rs"
Cohesion: 0.21
Nodes (29): add_clips(), add_effect(), add_fixtures(), apply_clip_fields(), build_steps(), call(), changed_scene(), create_scene() (+21 more)

### Community 177 - "Arrange"
Cohesion: 0.33
Nodes (6): Arrange, AlignH, AlignV, Grid, Reset, Row

### Community 179 - "ClipAction"
Cohesion: 0.12
Nodes (17): ClipAction, ApplyGrid, Copy, Cut, Delete, Duplicate, EditScene, Grid (+9 more)

### Community 180 - "AppState"
Cohesion: 0.08
Nodes (16): step_bank(), AppState, Focus, Bank, Effect, Scenes, Timeline, Mode (+8 more)

### Community 181 - ".show"
Cohesion: 0.35
Nodes (16): ai(), audio(), discord(), general(), hint(), listen_status(), midi(), obs() (+8 more)

### Community 182 - "ProgrammerMode"
Cohesion: 0.14
Nodes (8): Layer, Live, Programmer, Quick, quick_action(), Center, Off, On

### Community 183 - "scene_props.rs"
Cohesion: 0.05
Nodes (49): time_field(), time_field_compact(), editor(), advanced(), banks_of(), pick_tile(), Picker, picker_window() (+41 more)

### Community 184 - "discord.rs"
Cohesion: 0.06
Nodes (41): Activity, APPLICATION_ID, Discord, Fake, FRAME_MAX, handshake_and_activity(), Link, Link<S> (+33 more)

### Community 185 - "outline.rs"
Cohesion: 0.13
Nodes (11): drag_row(), DragFixtures, drop_marker(), move_objects(), moving_into_rotated_group_keeps_world_place(), natural(), natural_order(), Renaming (+3 more)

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
Cohesion: 0.14
Nodes (7): all_cells(), DEFAULT_HEIGHT, half(), MIN_TOP_HEIGHT, Show, Tracker, white()

### Community 190 - "text_field"
Cohesion: 0.09
Nodes (20): CANVAS_COLORS, canvas_swatches(), color_picker(), color_swatches(), hsv_color(), HUE_H, parse_hex(), PRESET_COLORS (+12 more)

### Community 191 - "PlanShape"
Cohesion: 0.20
Nodes (8): PlanShape, .ALL, BarHorizontal, BarVertical, Effect, Matrix, Round, Square

### Community 192 - "AudioPlayer"
Cohesion: 0.13
Nodes (8): AudioPlayer, fader_pickup_after_reset(), has_audio(), mute_and_fade(), WaveState, Failed, Loading, Ready

### Community 193 - "wheels.rs"
Cohesion: 0.16
Nodes (12): elide(), block(), color_of(), GAP, grid(), HEAD_H, release_menu(), SECTION_W (+4 more)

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

### Community 198 - "Mapper"
Cohesion: 0.27
Nodes (4): fixed_target(), is_value_control(), Mapper, Sent

### Community 201 - "Tab"
Cohesion: 0.12
Nodes (16): SettingsWindow, sidebar(), Tab, Ai, .ALL, Audio, Customize, Discord (+8 more)

### Community 202 - "Dialog<'a>"
Cohesion: 0.11
Nodes (6): Dialog<'a>, DialogResult, Kind, Cancel, Primary, Secondary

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

### Community 207 - "TouchItem"
Cohesion: 0.10
Nodes (17): turn_dial(), display_label(), item_target(), mapping_of(), button_on(), short_name(), target_menu(), ButtonStyle (+9 more)

### Community 208 - "OrbitCamera"
Cohesion: 0.24
Nodes (3): OrbitCamera, overview_shows_the_plan_unmirrored(), ray_through_center_hits_target()

### Community 209 - "fader.rs"
Cohesion: 0.16
Nodes (13): DOT_H, FaderEvent, Changed, None, Release, ToggleFx, fine_mark(), HANDLE (+5 more)

### Community 210 - "Stream Deck"
Cohesion: 0.22
Nodes (9): Devices, Dials, For developers, Good to know, Look of the keys, Pages, Setting up, Stream Deck (+1 more)

### Community 211 - "qlc-bundle.rs"
Cohesion: 0.23
Nodes (8): git(), main(), run(), dedupe_keys(), git(), main(), qxf_files(), run()

### Community 212 - "hid.rs"
Cohesion: 0.43
Nodes (3): HID, lock(), with()

### Community 213 - "Event"
Cohesion: 0.17
Nodes (11): changes(), Event, Connected, DialPress, DialTurn, Gone, Key, Sensor (+3 more)

### Community 214 - "measure.rs"
Cohesion: 0.26
Nodes (5): End, Measure, snap_points(), SNAP_PX, project()

### Community 215 - "dip.rs"
Cohesion: 0.47
Nodes (4): on_switches(), roundtrip(), switch_value(), SWITCHES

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
Cohesion: 0.18
Nodes (10): ChannelRange, finds_the_same_position_on_another_wheel(), matching_range(), MIN_RAINBOW, MIN_SWEEP, RangeUse, Slot, Sweep (+2 more)

### Community 221 - "lock.rs"
Cohesion: 0.31
Nodes (7): digest(), hash_and_verify(), hash_password(), hex(), MASTER, unlocks(), verify()

### Community 222 - "Mounting"
Cohesion: 0.40
Nodes (5): Mounting, Half, Left, Swapped, Upright

### Community 223 - "super"
Cohesion: 0.13
Nodes (9): APC_MK2_PALETTE, palette_lookup(), bx(), find_box(), mp4_duration_ms(), reads_mp4_length(), VideoOutput, Browser (+1 more)

### Community 224 - "show.rs"
Cohesion: 0.10
Nodes (26): address_map_marks_ranges(), aim_moving_head_respects_limits(), FixtureLimits, groups_follow_fixture_removal(), json_roundtrip(), LEGACY_UNIVERSES, id_type!, MAX_UNIVERSES (+18 more)

### Community 225 - "settings_window.rs"
Cohesion: 0.16
Nodes (11): AUTOSAVE_MINUTES, customize(), feedback_status(), full_combo(), HEIGHT, qr_code(), SCALES, SIDEBAR_W (+3 more)

### Community 226 - "Protocol"
Cohesion: 0.50
Nodes (4): Protocol, Main, Mini, Original

### Community 227 - "ObsAction"
Cohesion: 0.19
Nodes (12): add_block_menu(), AddBlock, Audio, Obs, ObsSettings, Video, default_media_track(), OBS_CLIP_MS (+4 more)

### Community 230 - "Pick"
Cohesion: 0.27
Nodes (10): deg_quat(), euler_matches_core_rotation(), GizmoDrag, Pick, Fixture, Object, quat_deg(), rotate_all() (+2 more)

### Community 231 - "look.rs"
Cohesion: 0.16
Nodes (23): K, color_wheel_gets_nearest_slot(), is_color(), Look, LookTarget, Channel, VirtualDimmer, nearest_slot() (+15 more)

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

### Community 237 - "SlotKind"
Cohesion: 0.21
Nodes (7): SlotKind, .ALL, Color, Frost, Gobo, Open, Prism

### Community 239 - ".subgroup_bar"
Cohesion: 0.33
Nodes (7): SubAction, AddSelection, Delete, New, Rename, ReplaceWithSelection, SetName

### Community 240 - "pointer"
Cohesion: 0.67
Nodes (3): hovering(), os_cursor(), pointer()

### Community 241 - "video_out.rs"
Cohesion: 0.12
Nodes (18): CHUNK, DEFAULT_PORT, get(), header(), host_ok(), lock(), media_id(), mime() (+10 more)

### Community 243 - "ProfileChannel"
Cohesion: 0.36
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

### Community 249 - "Effect"
Cohesion: 0.36
Nodes (8): apply_effect(), apply_effect_hold(), feature_levels(), luma(), to_rgb(), write_colors(), ch(), Effect

### Community 250 - "Transform"
Cohesion: 0.25
Nodes (7): Transform, .ALL, Center, HorizontalSymmetry, None, Reverse, VerticalSymmetry

### Community 251 - "Chase"
Cohesion: 0.38
Nodes (3): Chase, chase_starts_follows_and_stops(), show_with_timeline()

### Community 252 - "SceneKind"
Cohesion: 0.33
Nodes (4): SceneKind, Fx, Static, Super

### Community 253 - "collect_values"
Cohesion: 0.67
Nodes (4): channel_kind(), collect_values(), parse_hex(), resolve_channel()

### Community 257 - "with"
Cohesion: 0.29
Nodes (7): with, merge-multiple, name, path, pattern, persist-credentials, submodules

### Community 258 - "v1.8.0 - 2026-12-09"
Cohesion: 0.50
Nodes (4): Added, Changed, Fixed, v1.8.0 - 2026-12-09

### Community 260 - "Grip"
Cohesion: 0.40
Nodes (5): Grip, Body, Corner, EdgeX, EdgeY

### Community 261 - "Swatch"
Cohesion: 0.50
Nodes (4): Swatch, Auto, Color, Custom

### Community 276 - "mcp/src/profiles.rs"
Cohesion: 0.14
Nodes (12): DEFAULT_PORT, MemoryProfiles, ProfileStore, create_list_update_delete(), delete(), format(), get(), list() (+4 more)

### Community 348 - "views/touch.rs"
Cohesion: 0.05
Nodes (61): ControlViews, moved_out(), programmer_rail(), t(), color(), channel_label(), combo(), hint() (+53 more)

## Knowledge Gaps
- **761 isolated node(s):** `Update`, `Loading`, `Loading`, `Failed`, `Added` (+756 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1969 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **24 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Show` connect `Show` to `SoundPlayer`, `app.rs`, `patch_grid.rs`, `import.rs`, `programmer.rs`, `tools.rs`, `fx.rs`, `RoomMap`, `replace_dialog.rs`, `media.rs`, `ChannelRef`, `Control`, `session`, `EffectKind`, `autosave.rs`, `rig.rs`, `room_plan.rs`, `fire`, `tests.rs`, `ofl/src/lib.rs`, `missing_audio.rs`, `timeline/tests.rs`, `app/src/obs.rs`, `wheels_tests.rs`, `runtime.rs`, `scene_grid.rs`, `Snapshot`, `Control`, `deck.rs`, `replace.rs`, `DmxCraftApp`, `tools.rs`, `replace/tests.rs`, `remote/mod.rs`, `AppState`, `src/touch.rs`, `sync/mod.rs`, `scene_props.rs`, `src/heads.rs`, `props.rs`, `src/tracking.rs`, `text_field`, `scene_import.rs`, `Scene`, `plan_replace`, `stage_canvas.rs`, `feature.rs`, `motion.rs`, `viz/mod.rs`, `TouchItem`, `theme.rs`, `OrbitCamera`, `timecode.rs`, `measure.rs`, `GroupMember`, `.show`, `engine.rs`, `views/touch.rs`, `ChannelKind`, `show.rs`, `Pick`, `layout.rs`, `paint_item`, `stream_deck/tests.rs`, `app.rs`, `Placement`, `Theme`, `snap.rs`, `patch_export.rs`, `ProgrammerMode`, `Object`, `core/src/lib.rs`, `BankScope`, `Effect`, `collect_values`?**
  _High betweenness centrality (0.113) - this node is a cross-community bridge._
- **Are the 254 inferred relationships involving `t()` (e.g. with `.apply_menu()` and `.autosave_tick()`) actually correct?**
  _`t()` has 254 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Update`, `Loading`, `Loading` to the rest of the system?**
  _761 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `SoundPlayer` be split into smaller, more focused modules?**
  _Cohesion score 0.11522048364153627 - nodes in this community are weakly interconnected._
- **Why does `Engine` connect `ChannelRef` to `app.rs`, `patch_grid.rs`, `programmer.rs`, `ui_tests.rs`, `audio_trigger_ui.rs`, `tools.rs`, `replace_dialog.rs`, `mcp/src/venue.rs`, `fx_ui.rs`, `EffectKind`, `ViewCtx`, `mcp/src/profiles.rs`, `rig.rs`, `tests.rs`, `fire`, `varispeed.rs`, `timeline/tests.rs`, `app/src/obs.rs`, `wheels_tests.rs`, `t`, `runtime.rs`, `mcp.rs`, `Calibrate`, `scene_grid.rs`, `Snapshot`, `global.rs`, `Control`, `replace.rs`, `DmxCraftApp`, `tools.rs`, `remote/mod.rs`, `.show`, `ProgrammerMode`, `sync/mod.rs`, `scene_props.rs`, `src/heads.rs`, `DmxOutput`, `stage.rs`, `text_field`, `scene_import.rs`, `AudioPlayer`, `wheels.rs`, `control/timeline.rs`, `deck.rs`, `Mapper`, `app/src/audio.rs`, `Show`, `Obs`, `TouchItem`, `timecode.rs`, `Shuffle`, `.ui`, `.show`, `engine.rs`, `views/touch.rs`, `Sync`, `show.rs`, `settings_window.rs`, `audio_triggers.rs`, `paint_item`, `stream_deck/tests.rs`, `app.rs`, `Theme`, `.subgroup_bar`, `ProgrammerMode`, `core/src/lib.rs`, `feedback.rs`, `Chase`, `mcp.rs`, `SettingsCx`?**
  _High betweenness centrality (0.111) - this node is a cross-community bridge._
- **Should `app.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.0990990990990991 - nodes in this community are weakly interconnected._
- **Why does `Ui` connect `fx_ui.rs` to `app.rs`, `patch_grid.rs`, `programmer.rs`, `views/sound.rs`, `audio_trigger_ui.rs`, `blocks.rs`, `replace_dialog.rs`, `Control`, `Clip`, `ViewCtx`, `MenuAction`, `changelog.rs`, `menu.rs`, `rig.rs`, `.row`, `t`, `scene_grid.rs`, `Control`, `deck.rs`, `DmxCraftApp`, `.show`, `time_field.rs`, `scene_props.rs`, `outline.rs`, `stage.rs`, `Knob<'a>`, `text_field`, `scene_import.rs`, `wheels.rs`, `stage_canvas.rs`, `Tab`, `titlebar.rs`, `Dialog<'a>`, `TouchItem`, `fader.rs`, `.ui`, `views/touch.rs`, `settings_window.rs`, `ObsAction`, `status.rs`, `paint_item`, `app.rs`, `drag.rs`, `widgets/wheel.rs`, `Theme`, `.subgroup_bar`, `.show_items`?**
  _High betweenness centrality (0.080) - this node is a cross-community bridge._