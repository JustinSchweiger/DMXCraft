# Graph Report - DmxCraft  (2026-12-21)

## Corpus Check
- 214 files · ~445,392 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 22 file(s) not represented in the graph (top: (none) 5, .ttf 4, .ico 2)

## Summary
- 6234 nodes · 16141 edges · 250 communities (227 shown, 23 thin omitted)
- Extraction: 96% EXTRACTED · 4% INFERRED · 0% AMBIGUOUS · INFERRED: 710 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `4f9131b1`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- SoundPlayer
- library_panel.rs
- discord.rs
- import.rs
- stream_deck/look.rs
- programmer.rs
- SoundBoard
- steps
- fx.rs
- .update
- mapping/mod.rs
- ChannelRef
- replace_dialog.rs
- viz/library.rs
- jobs
- with
- vm116.rs
- OBS integration
- Timeline
- MenuAction
- Control
- Deserialize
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
- viz/render.rs
- dmxcraft
- core/src/lib.rs
- t
- TimelineView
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
- t
- replace/tests.rs
- menu.rs
- remote/mod.rs
- src/touch.rs
- send_frame
- changelog.rs
- sync/mod.rs
- src/heads.rs
- Venue
- network.rs
- DmxOutput
- stage.rs
- Knob<'a>
- Profile
- Timeline
- control/timeline.rs
- plan_replace
- steps
- fader.rs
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
- ProfileChannel
- call
- timecode.rs
- scene_import.rs
- Shuffle
- FontId
- OrbitCamera
- ShutterEffect
- devices.rs
- profile.rs
- ChannelRef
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
- Control
- paint_item
- stream_deck/tests.rs
- audio_trigger_ui.rs
- Placement
- GroupMember
- show.rs
- Changelog
- duration
- snap.rs
- Designed
- patch_export.rs
- ProgrammerMode
- Object
- TouchKind
- EffectKind
- osc.rs
- convert.rs
- feedback.rs
- streamdeck.rs
- mcp.rs
- Driver
- crash.rs
- plan
- streamdeck/tests.rs
- Command
- global.rs
- super
- CurveShape
- dialog.rs
- qlc-bundle.rs
- Obs
- props.rs
- i18n/mod.rs
- mcp/src/venue.rs
- media.rs
- Theme
- ClipContent
- enttec_pro.rs
- gltf_import.rs
- window.rs
- Clip
- Serialize
- send
- Function
- model.rs
- Tab
- .marker_lane
- AudioPlayer
- IconButton
- updater.rs
- app/src/profiles.rs
- builtin_fixture_types
- streamdeck.rs
- file_dialog.rs
- FxHasher
- instant
- outline.rs
- app/src/obs.rs
- drag.rs
- ev2.rs
- Problem
- server.rs
- mcp.rs
- Calibrate
- Effect
- Snapshot
- StreamDecks
- FixtureLimits
- midi.rs
- README.md
- tools.rs
- Arrange
- ClipAction
- Write
- engine.rs
- .show
- scene_props.rs
- DialogKind
- AppState
- Keyboard and MIDI mapping
- AI assistant (MCP)
- 3D visualizer
- ColorPreset
- color_picker.rs
- PlanShape
- settings.rs
- Mesh
- SOUND tab
- super
- env
- OSC, tempo and timecode
- .end_frame
- de.rs
- lock.rs
- stream_deck.rs
- Dialog<'a>
- Touch surface
- Discord status
- Engine
- build-local-artifacts
- Serialize
- select_all
- plain
- Stream Deck
- SlotKind
- hid.rs
- Event
- Port
- bridge.rs
- UpdateBadge
- label_tokens
- Quality
- DeckInfo
- collect_values
- Fake
- Mounting
- .update
- SceneKind
- Mode
- Protocol
- ChaserPreset
- FooterButton<'a>
- Physics
- views/sound.rs
- look.rs
- announce
- CanvasMode
- plan.rs
- Mode
- release.ps1
- OutlineTab
- desktop.rs
- resize_handles
- pointer
- video_out.rs
- release-install.md
- v1.7.0 - 2026-11-30
- with
- measure.rs
- mcp/src/profiles.rs
- views/touch.rs

## God Nodes (most connected - your core abstractions)
1. `Ui` - 345 edges
2. `Engine` - 313 edges
3. `t()` - 300 edges
4. `Show` - 254 edges
5. `AppState` - 160 edges
6. `Icon` - 124 edges
7. `ViewCtx` - 116 edges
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

## Communities (250 total, 23 thin omitted)

### Community 1 - "library_panel.rs"
Cohesion: 0.09
Nodes (22): LibraryDrag, BuilderRequest, Edit, New, Open, Template, template(), builtin_types() (+14 more)

### Community 2 - "discord.rs"
Cohesion: 0.13
Nodes (14): APPLICATION_ID, FRAME_MAX, long_text_is_cut(), MIN_GAP, OP_CLOSE, OP_FRAME, OP_HANDSHAKE, OP_PING (+6 more)

### Community 3 - "import.rs"
Cohesion: 0.10
Nodes (41): dot_shows_the_worst_state(), address_wins_over_name_and_every_fixture_is_used_once(), by_name(), cv(), empty(), FixtureLink, FixtureMatch, FixtureMatchEntry (+33 more)

### Community 4 - "stream_deck/look.rs"
Cohesion: 0.07
Nodes (27): fitted(), KeyLook, paint_dial(), paint_key(), paint_page_name(), rgb(), arrange(), ATLAS_W (+19 more)

### Community 5 - "programmer.rs"
Cohesion: 0.12
Nodes (32): Category, All, Beam, Color, Dimmer, Gobo, .ITEMS, category_list() (+24 more)

### Community 6 - "SoundBoard"
Cohesion: 0.09
Nodes (14): Deck, DECKS, default_board_is_not_saved_and_old_shows_load(), file_name(), MIN_WIDTH, Pad, pad_grid_keeps_used_pads(), PAD_GRID_MAX (+6 more)

### Community 7 - "steps"
Cohesion: 0.09
Nodes (22): env, CARGO_TERM_COLOR, jobs, test, os, name, on, pull_request (+14 more)

### Community 8 - "fx.rs"
Cohesion: 0.18
Nodes (25): all_presets_render_every_beam(), apply(), Beam, beams(), burst_width_widens_rings(), color_span(), ColorFx, fbm() (+17 more)

### Community 9 - ".update"
Cohesion: 0.15
Nodes (11): Link, run(), session(), Shared, Status, Connected, Connecting, Failed (+3 more)

### Community 10 - "mapping/mod.rs"
Cohesion: 0.15
Nodes (21): bank_step_wraps(), button(), channel_mapping_sets_live_value(), channel_name(), describe(), describe_mapping(), fire(), fixed_channels_work_without_selection() (+13 more)

### Community 12 - "replace_dialog.rs"
Cohesion: 0.07
Nodes (28): add_menu_with_obs_lists_scenes_and_sources_in_submenus(), add_menu_without_obs_offers_the_settings_instead_of_empty_lists(), blocks_and_the_play_position_snap_to_markers(), context_menus_add_rename_and_delete_markers(), double_click_renames_marker_and_track_with_the_whole_name_selected(), dragging_moves_a_marker_past_another_and_keeps_which_is_which(), keys_jump_between_markers_and_clicks_select_them(), live_mode_can_jump_but_not_edit() (+20 more)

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
Nodes (29): DmxDevice, list(), all_zero_frame_is_compressed(), COMPRESSED_SLOTS, DATA_SLOTS, devices(), encode_frame(), full_frame_uses_data_reports() (+21 more)

### Community 17 - "OBS integration"
Cohesion: 0.25
Nodes (7): Browser source, OBS actions, OBS integration, Setup, Sound of videos, Tips, Video blocks

### Community 18 - "Timeline"
Cohesion: 0.10
Nodes (13): FLAG_W, MARKER_H, marker_label(), marker_lane_h(), marker_times(), MarkerUi, PASSED_MS, RENAME_W (+5 more)

### Community 19 - "MenuAction"
Cohesion: 0.08
Nodes (25): MenuAction, About, AudioFade, AudioMaster, AudioMute, CheckUpdates, DmxLevels, ImportScenes (+17 more)

### Community 20 - "Control"
Cohesion: 0.09
Nodes (21): default_feedback(), add_find_and_json(), ButtonMode, Toggle, Value, Feedback, FeedbackState, Input (+13 more)

### Community 21 - "Deserialize"
Cohesion: 0.27
Nodes (7): bx(), find_box(), mp4_duration_ms(), reads_mp4_length(), VideoOutput, Browser, Media

### Community 22 - "Icon"
Cohesion: 0.02
Nodes (86): Icon, AlignH, AlignV, ArrangeGrid, ArrangeRow, ArrowsH, Builder, Camera (+78 more)

### Community 23 - "core/src/audio.rs"
Cohesion: 0.06
Nodes (45): audio_segment(), analyze(), Analyzer, AudioAnalysis, AudioGrid, AudioSegment, bands_separate_kick_and_hats(), bassline_and_intro_keep_the_grid() (+37 more)

### Community 24 - "rig.rs"
Cohesion: 0.15
Nodes (26): Beam, bracket(), build(), cell_light(), color_wheel(), cube(), cylinder(), gobo() (+18 more)

### Community 25 - "steps"
Cohesion: 0.08
Nodes (24): env, runs-on, steps, timeout-minutes, GH_TOKEN, TAG, tag, jobs (+16 more)

### Community 26 - "host"
Cohesion: 0.29
Nodes (7): env, if, needs, outputs, runs-on, host, val

### Community 27 - "tests.rs"
Cohesion: 0.06
Nodes (61): Desk, dial_follows_the_mouse(), find(), keys_trigger_when_not_editing(), page_is_added_filled_and_arranged(), page_is_offered_in_the_web_remote_by_a_switch(), page_key_changes_the_page_shown(), SIZE (+53 more)

### Community 28 - "fx_ui.rs"
Cohesion: 0.10
Nodes (36): builtin(), load_user(), named(), NamedPalette, path(), save_user(), Id, color_fx_ui() (+28 more)

### Community 29 - "Note"
Cohesion: 0.05
Nodes (41): Note, .ALL, AmberFolded, AnglesClamped, AnglesKept, BrightnessToDimmer, CellsDropped, CellsRepeated (+33 more)

### Community 30 - "ofl/src/lib.rs"
Cohesion: 0.12
Nodes (16): OflError, Invalid, Json, Skip, best_match_finds_easy_view_names(), embedded_library_has_ofl_and_qlc(), embedded_library_loads(), EMBEDDED_OFL (+8 more)

### Community 31 - "missing_audio.rs"
Cohesion: 0.19
Nodes (12): AUDIO_EXT, CHECK_EVERY, file_name(), finds_missing_and_relinks_keeping_cut(), folder_search_matches_file_names(), index_folder(), missing_id(), MissingAudio (+4 more)

### Community 32 - "viz/render.rs"
Cohesion: 0.09
Nodes (16): ADDITIVE, BLOOM_LEVELS, DEPTH, Frame3d, fullscreen_pipeline(), Globals, HDR, Instance (+8 more)

### Community 33 - "dmxcraft"
Cohesion: 0.80
Nodes (5): dmxcraft, dmxcraft-core, dmxcraft-mcp, dmxcraft-ofl, dmxcraft-output

### Community 34 - "core/src/lib.rs"
Cohesion: 0.06
Nodes (12): ChannelRange, open_value_takes_the_highest_open_range(), RangeEffect, Closed, Color, Gobo, Open, Other (+4 more)

### Community 36 - "t"
Cohesion: 0.05
Nodes (61): fine_mark(), kind_color(), paint_symbol(), capability_fields(), card_row(), category_label(), check(), color_label() (+53 more)

### Community 37 - "TimelineView"
Cohesion: 0.17
Nodes (6): fmt_ms(), LaneGrab, Level, Point, Segment, TimelineView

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
Nodes (30): ChannelDef, nearest_slot(), slot_color(), channels_key(), apply_replace(), apply_to_engine(), ChannelRow, count_controls() (+22 more)

### Community 43 - ".end_frame"
Cohesion: 0.14
Nodes (24): alt_click(), button_rect(), fader(), fader_channels(), in_rotated(), overlay_id(), Pick, pick_full() (+16 more)

### Community 44 - "deck.rs"
Cohesion: 0.10
Nodes (21): MK2, PLUS, arrow_keys_stay_on_the_grid(), bank_fills_the_free_keys_once(), BODY_PAD, deck_grid_of(), DIAL_H, Edit (+13 more)

### Community 45 - "Gpu"
Cohesion: 0.12
Nodes (14): Bloom, buffer(), Gpu, GpuMesh, MeshKey, Cone, Cube, Cylinder (+6 more)

### Community 46 - "DMXCraft – notes for AI assistants"
Cohesion: 0.40
Nodes (4): DMXCraft – notes for AI assistants, Orientation (save tokens), Rules, Structure

### Community 47 - "DmxCraftApp"
Cohesion: 0.07
Nodes (14): Changes, Installed, Update, DmxCraftApp, fill_types(), LockDialog, repair_window_size(), AutoSave (+6 more)

### Community 48 - "t"
Cohesion: 0.11
Nodes (42): t(), MidiDevice, Settings, ai(), audio(), AUTOSAVE_MINUTES, customize(), discord() (+34 more)

### Community 49 - "replace/tests.rs"
Cohesion: 0.21
Nodes (33): a_type_the_show_already_uses_is_not_overwritten(), cells_map_one_to_one(), cmy(), cmy_flags_and_mixed_colors(), color_wheel_to_rgb_and_back(), details_list_every_channel(), drgb(), effect_scenes_open_the_new_dimmer() (+25 more)

### Community 50 - "menu.rs"
Cohesion: 0.08
Nodes (12): begin(), context(), dropdown(), ICON_SLOT, item(), ITEM_H, MenuItem, MenuItem<'a> (+4 more)

### Community 51 - "remote/mod.rs"
Cohesion: 0.05
Nodes (51): addresses(), APP_JS, apply(), CLIENT_TIMEOUT, Cmd, Color, Press, Track (+43 more)

### Community 52 - "src/touch.rs"
Cohesion: 0.11
Nodes (15): deck_page_holds_one_element_per_key(), deck_pages_load_and_deleted_pages_leave_no_target(), DeckSlot, Dial, Key, images_are_pruned_and_old_integer_positions_load(), items_find_free_spots(), json_roundtrip_and_cleanup() (+7 more)

### Community 53 - "send_frame"
Cohesion: 0.10
Nodes (16): Box<dyn serialport::SerialPort>, BREAK, DMX_BAUD, DmxLine, frame_is_break_mark_startcode_and_512_channels(), frame_over_pseudo_terminal(), FRAME_TIME, FTDI_VENDOR_ID (+8 more)

### Community 54 - "changelog.rs"
Cohesion: 0.05
Nodes (43): browser(), EMBEDDED, every_known_group_has_its_own_mark_and_color(), Group, group_title(), installed(), Kind, Added (+35 more)

### Community 55 - "sync/mod.rs"
Cohesion: 0.08
Nodes (26): FeedbackConfig, artnet_timecode_arrives_over_udp(), Config, DEFAULT_OSC_PORT, find_scene(), Info, LINK_PEER_TIMEOUT, listen() (+18 more)

### Community 57 - "src/heads.rs"
Cohesion: 0.09
Nodes (31): a_layout_without_heads_turns_recognition_off(), bar(), blocks_are_found_between_master_channels(), ch(), channels_of_the_fixture_are_set_on_their_head(), detect_heads(), distribute_blocks(), FixtureType (+23 more)

### Community 58 - "Venue"
Cohesion: 0.12
Nodes (10): load_file(), Environment, fixture_folders_are_exclusive(), FixtureFolder, hang_below_nearest_truss(), Material, Texture, Object (+2 more)

### Community 59 - "network.rs"
Cohesion: 0.11
Nodes (24): ARTNET_KEY, SACN_KEY, artnet_arrives_at_the_destination(), ARTNET_BROADCAST, artnet_destination(), ARTNET_LEN, artnet_packet(), artnet_packet_layout() (+16 more)

### Community 60 - "DmxOutput"
Cohesion: 0.08
Nodes (10): addresses_are_one_based(), DmxFrame, UNIVERSE_SIZE, NullOutput, RecordingOutput, DmxOutput, OutputError, NotFound (+2 more)

### Community 61 - "stage.rs"
Cohesion: 0.08
Nodes (29): click_selection(), copy_look(), fx_button(), GroupAction, AddSelection, Delete, New, Open (+21 more)

### Community 63 - "Profile"
Cohesion: 0.13
Nodes (5): AppProfiles, MemoryProfiles, fine_names(), Profile, rename_and_resolution_update_modes()

### Community 65 - "Timeline"
Cohesion: 0.13
Nodes (15): Scene, audio_grid_sets_tempo_and_offset(), fade_curve_fast_then_slow(), fades(), group_moves_together_without_covering_others(), level_points_shape_the_course(), linked_blocks_stay_together(), markers_from_other_tools_get_ids_and_order() (+7 more)

### Community 66 - "control/timeline.rs"
Cohesion: 0.07
Nodes (28): audio_marks(), AUDIO_TRACK_H, DEFAULT_CLIP_MS, Drag, FadeIn, FadeOut, Lead, Left (+20 more)

### Community 67 - "plan_replace"
Cohesion: 0.17
Nodes (12): K, context(), Layout<'a>, MIX, NAMED, norm(), plan_replace(), rgb_channels() (+4 more)

### Community 68 - "steps"
Cohesion: 0.10
Nodes (19): jobs, msi, runs-on, steps, name, on, push, workflow_dispatch (+11 more)

### Community 69 - "fader.rs"
Cohesion: 0.14
Nodes (8): Fader, FaderEvent, Changed, None, Release, ToggleFx, FaderRange, fader_ranges()

### Community 70 - "stage_canvas.rs"
Cohesion: 0.13
Nodes (21): AMBER, BOX, Camera, fit(), fixture_pos(), fixture_rect(), live_colors(), paint_effects() (+13 more)

### Community 71 - "app/src/audio.rs"
Cohesion: 0.13
Nodes (16): analysis(), analyze_file(), cache_file(), DECLICK, duration_ms(), has_sound(), mp3_decoder_can_seek(), open_decoder() (+8 more)

### Community 72 - "Show"
Cohesion: 0.10
Nodes (13): Item, aim_moving_head_respects_limits(), .VIRTUAL_DIMMER, Fixture, Group, paste_fixtures_finds_free_addresses_and_names(), PatchError, BadUniverse (+5 more)

### Community 73 - "feature.rs"
Cohesion: 0.16
Nodes (15): apply_levels(), block(), chaser_levels(), ChaserFx, curve_levels(), curve_phasing_shifts_beams(), CurveFx, custom_value() (+7 more)

### Community 74 - "titlebar.rs"
Cohesion: 0.15
Nodes (25): clip(), delete(), HEIGHT, k(), levels(), lock(), main_menu(), ExportPatchList (+17 more)

### Community 75 - "core/src/venue.rs"
Cohesion: 0.12
Nodes (11): aim_at_points_beam_to_target(), aiming_a_moving_head_inverts_its_direction(), IDENTITY, moving_head_aim(), moving_head_direction(), mul(), rotation(), rotation_order_x_then_y_then_z() (+3 more)

### Community 76 - "motion.rs"
Cohesion: 0.06
Nodes (36): along(), apply(), catmull(), circle_goes_round(), dist(), EaseScope, Cycle, Leg (+28 more)

### Community 77 - "fx/mapping.rs"
Cohesion: 0.17
Nodes (9): every_preset_gives_colors(), glyph(), local_inside_and_outside(), MappingFx, mix(), smooth(), text_level(), transform() (+1 more)

### Community 78 - "viz/mod.rs"
Cohesion: 0.07
Nodes (36): apply_placement(), AXIS_COLORS, decode_texture(), deg_quat(), euler_matches_core_rotation(), floor_plan(), FloorShape, GizmoDrag (+28 more)

### Community 79 - "theme.rs"
Cohesion: 0.05
Nodes (77): accent(), accent_dim(), accent_hover(), Active, apply(), BAND_HIGH, BAND_LOW, BAND_MID (+69 more)

### Community 80 - "ProfileChannel"
Cohesion: 0.15
Nodes (8): add_range_until_every_value_is_used(), cap_for_kind(), Capability, last_matching(), normalize_repairs_gaps(), ProfileChannel, ranges(), ranges_always_cover_0_to_255()

### Community 81 - "call"
Cohesion: 0.20
Nodes (33): add_clips(), add_effect(), add_fixtures(), apply_clip_fields(), apply_scene_fields(), build_steps(), call(), changed_scene() (+25 more)

### Community 82 - "timecode.rs"
Cohesion: 0.09
Nodes (22): midi_timecode(), add_frames(), ARTNET_PORT, artnet_timecode(), Chase, chase_starts_follows_and_stops(), CHASE_TOLERANCE_MS, Clock (+14 more)

### Community 83 - "scene_import.rs"
Cohesion: 0.14
Nodes (21): bank_row(), body(), DETAILS_H, INDENT, labels(), list(), MARK, Off (+13 more)

### Community 84 - "Shuffle"
Cohesion: 0.13
Nodes (5): Engine, PlayingScene, Random, Rng, Shuffle

### Community 85 - "FontId"
Cohesion: 0.17
Nodes (4): Doc<'a>, font_name(), FontId, caption()

### Community 86 - "OrbitCamera"
Cohesion: 0.11
Nodes (10): apply_camera(), camera_json(), camera_views_and_values(), find_point(), quality(), quality_key(), VizView, OrbitCamera (+2 more)

### Community 87 - "ShutterEffect"
Cohesion: 0.15
Nodes (12): ShutterEffect, .ALL, Burst, Closed, Lightning, Open, Pulse, RampDown (+4 more)

### Community 88 - "devices.rs"
Cohesion: 0.13
Nodes (10): DeviceOutput, health_with(), list_devices(), missing_devices_are_reported_not_fatal(), network_outputs_are_always_listed(), NetworkConfig, open_without_assignment_fails_clearly(), run_worker() (+2 more)

### Community 89 - "profile.rs"
Cohesion: 0.09
Nodes (20): beam_angle_order_gives_the_zoom_direction(), CATEGORIES, DMX_CONNECTORS, entity(), entity_text(), fixture_types_detect_kinds_and_keep_keys(), heads_of_a_mode_reach_the_fixture_type(), import_real_ofl_with_16bit_ranges() (+12 more)

### Community 90 - "ChannelRef"
Cohesion: 0.11
Nodes (3): lerp(), PlayingScene, ChannelRef

### Community 92 - "app.js"
Cohesion: 0.06
Nodes (77): alpha(), api(), applyTheme(), askPin(), buildTabs(), clamp(), colorOf(), contain() (+69 more)

### Community 93 - "runtime.rs"
Cohesion: 0.16
Nodes (11): engine_keeps_running_without_device(), output_keeps_running_after_a_panic_elsewhere(), OutputStatus, Connecting, Error, Running, Stopped, RECONNECT_DELAY (+3 more)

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

### Community 99 - "MapPreset"
Cohesion: 0.09
Nodes (22): default_palette(), MapPreset, .ALL, Bounce, Burst, Butterfly, Explosion, Fire (+14 more)

### Community 100 - "audio_triggers.rs"
Cohesion: 0.14
Nodes (11): compute(), env_key(), EnvState, Failed, Loading, Ready, fire(), is_fader() (+3 more)

### Community 101 - "qxf.rs"
Cohesion: 0.24
Nodes (11): channel_def(), child(), convert_qxf(), converts_modes_and_kinds(), kind_from_group(), kind_from_preset(), qlc_physical(), qlc_ranges() (+3 more)

### Community 102 - "status.rs"
Cohesion: 0.20
Nodes (14): dot_color(), Link, LinkState, Idle, Ok, Problem, load_color(), LOAD_CRITICAL (+6 more)

### Community 103 - "layout.rs"
Cohesion: 0.14
Nodes (20): ACCENT, both_variants_render_as_pdf_with_several_pages(), builtin_font(), bundled_fonts_have_the_needed_characters(), fit_widths(), INK, MUTED, NOTO_SEMIBOLD (+12 more)

### Community 104 - "Control"
Cohesion: 0.11
Nodes (19): Overlay, Control, AudioFade, AudioMaster, AudioMute, BankStep, Blackout, Channel (+11 more)

### Community 105 - "paint_item"
Cohesion: 0.17
Nodes (22): button_on(), content_rect(), fader_parts(), H_VALUE_W, label_galley(), led_color(), paint_contain(), paint_cover() (+14 more)

### Community 106 - "stream_deck/tests.rs"
Cohesion: 0.16
Nodes (16): button(), draw_keys(), every_key_and_strip_part_gets_a_picture(), fired(), key_triggers_like_a_touch_button(), lock_blocks_presses_but_not_releases(), long_press_waits(), looks_change_with_the_state_only() (+8 more)

### Community 107 - "audio_trigger_ui.rs"
Cohesion: 0.13
Nodes (15): apply_trigger_pick(), trigger_cx(), trigger_ui(), TriggerAction, CancelPick, None, Pick, TriggerCx (+7 more)

### Community 108 - "Placement"
Cohesion: 0.24
Nodes (14): core_direction_matches_visualizer(), hanging_moving_head_directions(), angles(), Calibration, CalPoint, finds_position_and_rotation_from_four_marks(), fit(), Head (+6 more)

### Community 109 - "GroupMember"
Cohesion: 0.22
Nodes (4): GroupMember, members_length(), SceneGroup, Show

### Community 110 - "show.rs"
Cohesion: 0.07
Nodes (30): address_map_marks_ranges(), BankScope, All, Bank, Banks, Off, OutsideBank, duplicate_zone_copies_scenes_behind_original() (+22 more)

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
Cohesion: 0.10
Nodes (13): ProgrammerMode, Blind, Edit, Live, items_mode(), Layer, Live, Programmer (+5 more)

### Community 117 - "Object"
Cohesion: 0.23
Nodes (8): axes(), Face, FaceDrag, faces(), hit(), MIN_LEN, paint(), SIZE

### Community 118 - "TouchKind"
Cohesion: 0.20
Nodes (8): TouchKind, Button, Color, Fader, Knob, Label, Tracking, Xy

### Community 119 - "EffectKind"
Cohesion: 0.09
Nodes (16): EffectKind, .ALL, ChaserFx, ColorFx, ColorMappings, CurveFx, Mappings, MoveFx (+8 more)

### Community 120 - "osc.rs"
Cohesion: 0.18
Nodes (17): decoded(), names_that_cannot_be_addresses_are_skipped(), cmd(), decode(), decode_into(), decodes_messages_and_bundles(), message(), OscArg (+9 more)

### Community 121 - "convert.rs"
Cohesion: 0.14
Nodes (26): angle_range(), capabilities(), channel_kind(), convert_fixture(), default_value(), degrees(), fine_aliases(), Lookup (+18 more)

### Community 122 - "feedback.rs"
Cohesion: 0.12
Nodes (19): diff(), FeedbackStatus, BadTarget, Error, NoTarget, Off, Sending, flag() (+11 more)

### Community 123 - "streamdeck.rs"
Cohesion: 0.23
Nodes (8): close_all(), device_thread(), Entry, locked(), scan_loop(), Shared, Unit, update_entries()

### Community 124 - "mcp.rs"
Cohesion: 0.17
Nodes (8): bridge_command(), installed_bridge(), McpLink, McpStatus, Error, Off, Running, VizJob

### Community 125 - "Driver"
Cohesion: 0.08
Nodes (12): Driver, ArtNet, EnttecPro, OpenDmx, Sacn, Udmx, Vm116, OutputConfig (+4 more)

### Community 126 - "crash.rs"
Cohesion: 0.18
Nodes (11): arm(), Armed, civil(), emergency_save(), install(), log_file(), marker_file(), MAX_LOG (+3 more)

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
Cohesion: 0.23
Nodes (15): apply(), button(), fader(), hidden_tracking_follow_works(), Input, Press, Value, MAX_HEIGHT (+7 more)

### Community 131 - "super"
Cohesion: 0.27
Nodes (3): glyph(), LIBRARY, paint()

### Community 132 - "CurveShape"
Cohesion: 0.14
Nodes (13): CurveShape, .ALL, Custom, InverseRamp, Pulse, Ramp, Random, Sine (+5 more)

### Community 133 - "dialog.rs"
Cohesion: 0.10
Nodes (15): FOOTER_H, FooterButton, HEADER_H, INPUT_H, LABEL_W, add_head(), current(), distributed() (+7 more)

### Community 134 - "qlc-bundle.rs"
Cohesion: 0.23
Nodes (8): git(), main(), run(), dedupe_keys(), git(), main(), qxf_files(), run()

### Community 136 - "props.rs"
Cohesion: 0.05
Nodes (40): grid_of(), fold_section(), ViewCtx, add_page(), add_deck_page(), grid_name(), new_page_menu(), VizView (+32 more)

### Community 137 - "i18n/mod.rs"
Cohesion: 0.13
Nodes (10): all_texts_translated(), DE, fill(), Lang, .ALL, De, En, tr! (+2 more)

### Community 138 - "mcp/src/venue.rs"
Cohesion: 0.43
Nodes (11): add_object(), add_truss_and_hang_fixture(), apply_object(), delete_objects(), get_venue(), num(), object_json(), place_fixtures() (+3 more)

### Community 139 - "media.rs"
Cohesion: 0.08
Nodes (29): add_block_menu(), AddBlock, Audio, Obs, ObsSettings, Video, default_media_track(), free_media_track() (+21 more)

### Community 140 - "Theme"
Cohesion: 0.03
Nodes (57): Theme, .ALL, Contrast, Daylight, Ember, Midnight, Night, Paper (+49 more)

### Community 141 - "ClipContent"
Cohesion: 0.12
Nodes (11): ClipContent, Audio, Group, Obs, Scene, Video, is_light(), Track (+3 more)

### Community 142 - "enttec_pro.rs"
Cohesion: 0.09
Nodes (14): ICON_PNG, texture(), window_icon(), END, FRAME, KEY_PREFIX, LABEL_SEND_DMX, message() (+6 more)

### Community 143 - "gltf_import.rs"
Cohesion: 0.17
Nodes (8): linear_to_srgb(), load(), loads_base_color_texture(), loads_embedded_triangle_with_node_transform(), MAX_TRIANGLES, percent_decode(), RawPart, smooth_normals()

### Community 144 - "window.rs"
Cohesion: 0.10
Nodes (25): color(), Mapper, channel_label(), combo(), hint(), LIST_H, MAP_EXT, MapFile (+17 more)

### Community 145 - "Clip"
Cohesion: 0.09
Nodes (17): paint_bands(), paint_beats(), paint_clip(), paint_segments(), paint_triggers(), track_header(), Clip, FadeCurve (+9 more)

### Community 146 - "Serialize"
Cohesion: 0.12
Nodes (7): APC_MK2_PALETTE, DeviceModel, .ALL, ApcMiniMk2, Generic, matching_output(), palette_lookup()

### Community 147 - "send"
Cohesion: 0.18
Nodes (11): Activity, Discord, run(), send(), Status, Connected, Connecting, Error (+3 more)

### Community 148 - "Function"
Cohesion: 0.12
Nodes (14): Function, .ALL, Cells, Color, Focus, Fog, Gobo, Intensity (+6 more)

### Community 149 - "model.rs"
Cohesion: 0.10
Nodes (6): B64, b64_decode(), b64_encode(), Model, ModelPart, part_roundtrip_through_json()

### Community 150 - "Tab"
Cohesion: 0.13
Nodes (14): Tab, Ai, .ALL, Audio, Customize, Discord, General, Midi (+6 more)

### Community 152 - "AudioPlayer"
Cohesion: 0.13
Nodes (8): AudioPlayer, fader_pickup_after_reset(), has_audio(), mute_and_fade(), WaveState, Failed, Loading, Ready

### Community 153 - "IconButton"
Cohesion: 0.14
Nodes (4): ICON_FAMILY, ICON_FILL_FAMILY, IconButton, paint_alert()

### Community 154 - "updater.rs"
Cohesion: 0.08
Nodes (29): APP_NAME, client(), github_latest(), install_kind(), installed_by_msi(), InstallKind, Browser, Msi (+21 more)

### Community 155 - "app/src/profiles.rs"
Cohesion: 0.23
Nodes (10): delete(), file(), load_all(), load_user(), save(), sort(), sort_user(), today() (+2 more)

### Community 156 - "builtin_fixture_types"
Cohesion: 0.18
Nodes (12): cv(), demo_is_valid(), demo_show(), empty_show(), ensure_builtin_types(), defaults_are_rendered(), dimmer_effects_dim_rgb_only_fixtures_lit_by_another_scene(), limits_cap_dimmer_and_position() (+4 more)

### Community 157 - "streamdeck.rs"
Cohesion: 0.17
Nodes (18): brightness_report(), changes(), feature(), Inputs, JPEG_QUALITY, key_of(), list(), logo_report() (+10 more)

### Community 158 - "file_dialog.rs"
Cohesion: 0.19
Nodes (6): Pending, Purpose, ImportScenes, OpenShow, SaveShowAs, SHOW_EXT

### Community 160 - "instant"
Cohesion: 0.25
Nodes (7): DeckState, Empty, Ended, Fading, Paused, Playing, Ready

### Community 161 - "outline.rs"
Cohesion: 0.09
Nodes (25): drag_row(), DragFixtures, DragObjects, FixtureSort, Address, Name, move_objects(), moving_into_rotated_group_keeps_world_place() (+17 more)

### Community 162 - "app/src/obs.rs"
Cohesion: 0.15
Nodes (14): auth_matches_obs_websocket_example(), auth_response(), b64(), browser_mode_creates_the_browser_source_and_serves_the_page(), Catalog, connects_and_plays_video_block(), DRIFT_MS, engine() (+6 more)

### Community 163 - "drag.rs"
Cohesion: 0.46
Nodes (3): drag_number(), endless_delta(), raw_available()

### Community 164 - "ev2.rs"
Cohesion: 0.11
Nodes (22): Missing, argb(), DEFAULT_TRUSS_LEN, Ev2Fixture, Ev2Import, import(), imports_geometry_and_fixtures(), node() (+14 more)

### Community 165 - "Problem"
Cohesion: 0.15
Nodes (19): problem_text(), Problem, DuplicateChannel, DuplicateInMode, DuplicateMode, EmptyChannelName, EmptyMode, EmptyModeName (+11 more)

### Community 166 - "server.rs"
Cohesion: 0.19
Nodes (7): bridge_forwards_to_server(), header(), http_roundtrip(), McpServer, origin_ok(), post(), serve()

### Community 167 - "mcp.rs"
Cohesion: 0.13
Nodes (17): AppEvent, ProfilesChanged, Saved, SelectScene, ToolCalled, DEFAULT_PORT, Host, call_tool() (+9 more)

### Community 169 - "Effect"
Cohesion: 0.31
Nodes (8): FxPreview, apply_effect(), apply_effect_hold(), feature_levels(), luma(), to_rgb(), write_colors(), Effect

### Community 170 - "Snapshot"
Cohesion: 0.29
Nodes (6): following_is_no_undo_step(), History, LIMIT, live_values_are_undoable(), Snapshot, undo_redo_roundtrip()

### Community 171 - "StreamDecks"
Cohesion: 0.22
Nodes (5): Pending, StreamDecks, Target, Key, Strip

### Community 173 - "midi.rs"
Cohesion: 0.20
Nodes (4): MidiEvent, MidiHub, parse(), parses_note_and_cc()

### Community 174 - "README.md"
Cohesion: 0.22
Nodes (7): Build from source, DMX interfaces, Documentation, Features, Install, License, Screenshots

### Community 176 - "tools.rs"
Cohesion: 0.08
Nodes (35): Prepare, any_obj(), base64(), boolean(), camera_schema(), clip_schema(), failed_add_effect_leaves_scene_unchanged(), failed_super_scene_leaves_nothing() (+27 more)

### Community 177 - "Arrange"
Cohesion: 0.33
Nodes (6): Arrange, AlignH, AlignV, Grid, Reset, Row

### Community 179 - "ClipAction"
Cohesion: 0.11
Nodes (17): ClipAction, ApplyGrid, Copy, Cut, Delete, Duplicate, EditScene, Grid (+9 more)

### Community 180 - "Write"
Cohesion: 0.25
Nodes (8): handshake_and_activity(), Link, Link<S>, read_frame(), read_reply(), ready(), refusals_are_errors(), write_frame()

### Community 181 - "engine.rs"
Cohesion: 0.12
Nodes (17): FadeState, In, Out, MAX_STEP_ADVANCES_PER_TICK, PAN_DEG_PER_S, RELEASE_DARK_MS, RELEASE_LIGHT_MS, SceneProgress (+9 more)

### Community 182 - ".show"
Cohesion: 0.33
Nodes (5): Desk, dialog_selects_imports_and_is_one_undo_step(), find(), finish(), SceneImport

### Community 183 - "scene_props.rs"
Cohesion: 0.05
Nodes (56): time_field(), time_field_compact(), hide_button(), mode_switch(), tool_separator(), toolbar(), editor(), advanced() (+48 more)

### Community 184 - "DialogKind"
Cohesion: 0.33
Nodes (6): DialogKind, ImportEv2, ImportModel, LoadTexture, LoadVenue, SaveVenue

### Community 185 - "AppState"
Cohesion: 0.05
Nodes (28): block_input(), ControlViews, edit_preview(), load_step(), moved_out(), OUTPUT_HZ, programmer_rail(), RAIL_W (+20 more)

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
Cohesion: 0.09
Nodes (17): ColorPreset, .ALL, Burst, KnightRider, Perlin, Plasma, Rainbow, RandomFill (+9 more)

### Community 190 - "color_picker.rs"
Cohesion: 0.08
Nodes (24): CANVAS_COLORS, canvas_swatches(), color_picker(), color_swatches(), hsv_color(), HUE_H, parse_hex(), PRESET_COLORS (+16 more)

### Community 191 - "PlanShape"
Cohesion: 0.20
Nodes (8): PlanShape, .ALL, BarHorizontal, BarVertical, Effect, Matrix, Round, Square

### Community 192 - "settings.rs"
Cohesion: 0.15
Nodes (7): cable_belongs_to_one_universe(), DECK_BRIGHTNESS, default_instance_name(), hidden_tabs_from_old_setting(), last_tab_stays(), RECENT_MAX, StreamDeckSettings

### Community 193 - "Mesh"
Cohesion: 0.37
Nodes (9): cone(), cube(), cylinder(), Mesh, meshes_are_valid(), plane(), truss(), tube() (+1 more)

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

### Community 198 - ".end_frame"
Cohesion: 0.24
Nodes (5): fires_id(), is_value_control(), Sent, states_id(), ui_states()

### Community 200 - "lock.rs"
Cohesion: 0.31
Nodes (7): digest(), hash_and_verify(), hash_password(), hex(), MASTER, unlocks(), verify()

### Community 201 - "stream_deck.rs"
Cohesion: 0.11
Nodes (17): Decks, DIAL_FINE, DIAL_STEP, first_page(), fitting(), go_to(), Held, held_for() (+9 more)

### Community 202 - "Dialog<'a>"
Cohesion: 0.07
Nodes (10): body(), Button, Dialog, Dialog<'a>, DialogResult, Kind, Cancel, Primary (+2 more)

### Community 203 - "Touch surface"
Cohesion: 0.50
Nodes (4): Adding elements, Editing, Operating, Touch surface

### Community 204 - "Discord status"
Cohesion: 0.50
Nodes (3): Discord status, For developers, Requirements

### Community 206 - "build-local-artifacts"
Cohesion: 0.22
Nodes (9): container, if, name, needs, runs-on, strategy, build-local-artifacts, fail-fast (+1 more)

### Community 207 - "Serialize"
Cohesion: 0.16
Nodes (6): all_cells(), DEFAULT_HEIGHT, half(), Show, Tracker, white()

### Community 208 - "select_all"
Cohesion: 0.31
Nodes (9): select_all(), StageView, SubAction, AddSelection, Delete, New, Rename, ReplaceWithSelection (+1 more)

### Community 209 - "plain"
Cohesion: 0.38
Nodes (8): cells(), Column, columns(), plain(), Style, Table, PatchRow, Doc

### Community 210 - "Stream Deck"
Cohesion: 0.22
Nodes (9): Devices, Dials, For developers, Good to know, Look of the keys, Pages, Setting up, Stream Deck (+1 more)

### Community 211 - "SlotKind"
Cohesion: 0.21
Nodes (7): SlotKind, .ALL, Color, Frost, Gobo, Open, Prism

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
Cohesion: 0.43
Nodes (5): dechunk(), error_for(), forward(), not_running_gives_error_with_id(), run()

### Community 216 - "UpdateBadge"
Cohesion: 0.17
Nodes (9): AudioInfo, TitleInfo, UpdateBadge, Available, Busy, Error, Installed, InstallerStarted (+1 more)

### Community 217 - "label_tokens"
Cohesion: 0.32
Nodes (5): label_with_glyphs(), label_tokens(), LabelPart, Icon, Text

### Community 218 - "Quality"
Cohesion: 0.25
Nodes (6): Quality, .ALL, High, Low, Medium, Ultra

### Community 219 - "DeckInfo"
Cohesion: 0.33
Nodes (5): DeckInfo, DeckState, Connected, Error, Found

### Community 220 - "collect_values"
Cohesion: 0.43
Nodes (6): channel_kind(), collect_values(), existing_fixtures(), fixture_json(), parse_hex(), resolve_channel()

### Community 221 - "Fake"
Cohesion: 0.40
Nodes (3): Fake, open_pipe(), Cursor

### Community 222 - "Mounting"
Cohesion: 0.40
Nodes (5): Mounting, Half, Left, Swapped, Upright

### Community 223 - ".update"
Cohesion: 0.29
Nodes (8): fire(), media_action(), media_settings(), names(), open(), read_json(), seek(), send_json()

### Community 224 - "SceneKind"
Cohesion: 0.33
Nodes (4): SceneKind, Fx, Static, Super

### Community 225 - "Mode"
Cohesion: 0.10
Nodes (14): Focus, Bank, Effect, Scenes, Timeline, Mode, Builder, Control (+6 more)

### Community 226 - "Protocol"
Cohesion: 0.50
Nodes (4): Protocol, Main, Mini, Original

### Community 227 - "ChaserPreset"
Cohesion: 0.25
Nodes (7): ChaserPreset, .ALL, Fill, Inward, Outward, Random, Single

### Community 230 - "views/sound.rs"
Cohesion: 0.11
Nodes (25): AUDIO_EXT, audio_files(), BAR_H, clock(), crossfade_bar(), deck_color(), DECK_H, deck_name() (+17 more)

### Community 231 - "look.rs"
Cohesion: 0.26
Nodes (14): color_wheel_gets_nearest_slot(), is_color(), Look, LookTarget, Channel, VirtualDimmer, position_in_degrees(), rgbw_to_rgb_and_back() (+6 more)

### Community 232 - "announce"
Cohesion: 0.25
Nodes (9): env, if, needs, runs-on, env, env, BUILD_MANIFEST_NAME, GH_TOKEN (+1 more)

### Community 233 - "CanvasMode"
Cohesion: 0.67
Nodes (3): CanvasMode, Edit, Select

### Community 234 - "plan.rs"
Cohesion: 0.27
Nodes (7): clamp(), default_position(), grid(), grid_fits_inside(), MARGIN, row(), row_is_evenly_spread()

### Community 235 - "Mode"
Cohesion: 0.67
Nodes (3): Mode, Build, Live

### Community 236 - "release.ps1"
Cohesion: 0.60
Nodes (3): Fail(), Run(), Undo()

### Community 237 - "OutlineTab"
Cohesion: 0.67
Nodes (3): OutlineTab, Fixtures, Objects

### Community 240 - "pointer"
Cohesion: 0.67
Nodes (3): hovering(), os_cursor(), pointer()

### Community 241 - "video_out.rs"
Cohesion: 0.11
Nodes (18): CHUNK, DEFAULT_PORT, get(), header(), host_ok(), lock(), media_id(), mime() (+10 more)

### Community 245 - "v1.7.0 - 2026-11-30"
Cohesion: 0.50
Nodes (4): Added, Changed, Fixed, v1.7.0 - 2026-11-30

### Community 257 - "with"
Cohesion: 0.29
Nodes (7): with, merge-multiple, name, path, pattern, persist-credentials, submodules

### Community 272 - "measure.rs"
Cohesion: 0.26
Nodes (5): End, Measure, snap_points(), SNAP_PX, project()

### Community 276 - "mcp/src/profiles.rs"
Cohesion: 0.36
Nodes (9): ProfileStore, create_list_update_delete(), delete(), format(), get(), list(), save(), summary() (+1 more)

### Community 348 - "views/touch.rs"
Cohesion: 0.07
Nodes (38): pad_look_rows(), add_tile(), COLORS, Drag, Move, Resize, GAP, GRID_STEPS (+30 more)

## Knowledge Gaps
- **756 isolated node(s):** `Update`, `Loading`, `Loading`, `Failed`, `Added` (+751 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1918 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **23 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Engine` connect `ChannelRef` to `library_panel.rs`, `global.rs`, `programmer.rs`, `Obs`, `props.rs`, `mapping/mod.rs`, `media.rs`, `Theme`, `replace_dialog.rs`, `mcp/src/venue.rs`, `window.rs`, `Clip`, `mcp/src/profiles.rs`, `.marker_lane`, `AudioPlayer`, `rig.rs`, `tests.rs`, `builtin_fixture_types`, `app/src/obs.rs`, `core/src/lib.rs`, `t`, `TimelineView`, `mcp.rs`, `FixtureAction`, `scene_grid.rs`, `Snapshot`, `Calibrate`, `replace.rs`, `DmxCraftApp`, `t`, `tools.rs`, `remote/mod.rs`, `engine.rs`, `.show`, `sync/mod.rs`, `scene_props.rs`, `AppState`, `src/heads.rs`, `stage.rs`, `color_picker.rs`, `control/timeline.rs`, `.end_frame`, `app/src/audio.rs`, `Show`, `stream_deck.rs`, `select_all`, `call`, `timecode.rs`, `scene_import.rs`, `Shuffle`, `ChannelRef`, `views/touch.rs`, `runtime.rs`, `.update`, `audio_triggers.rs`, `paint_item`, `stream_deck/tests.rs`, `audio_trigger_ui.rs`, `show.rs`, `ProgrammerMode`, `feedback.rs`, `mcp.rs`, `crash.rs`?**
  _High betweenness centrality (0.106) - this node is a cross-community bridge._
- **Are the 248 inferred relationships involving `t()` (e.g. with `.apply_menu()` and `.autosave_tick()`) actually correct?**
  _`t()` has 248 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Update`, `Loading`, `Loading` to the rest of the system?**
  _756 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `SoundPlayer` be split into smaller, more focused modules?**
  _Cohesion score 0.1310483870967742 - nodes in this community are weakly interconnected._
- **Why does `Show` connect `Show` to `library_panel.rs`, `import.rs`, `stream_deck/look.rs`, `programmer.rs`, `SoundBoard`, `fx.rs`, `.update`, `mapping/mod.rs`, `media.rs`, `replace_dialog.rs`, `Theme`, `ChannelRef`, `window.rs`, `measure.rs`, `Control`, `rig.rs`, `tests.rs`, `builtin_fixture_types`, `ofl/src/lib.rs`, `missing_audio.rs`, `app/src/obs.rs`, `core/src/lib.rs`, `FixtureAction`, `scene_grid.rs`, `Snapshot`, `.end_frame`, `Effect`, `deck.rs`, `replace.rs`, `DmxCraftApp`, `t`, `replace/tests.rs`, `tools.rs`, `remote/mod.rs`, `src/touch.rs`, `engine.rs`, `.show`, `sync/mod.rs`, `scene_props.rs`, `AppState`, `src/heads.rs`, `Venue`, `color_picker.rs`, `Timeline`, `plan_replace`, `stage_canvas.rs`, `feature.rs`, `motion.rs`, `viz/mod.rs`, `theme.rs`, `Serialize`, `call`, `timecode.rs`, `scene_import.rs`, `ChannelRef`, `views/touch.rs`, `collect_values`, `runtime.rs`, `layout.rs`, `stream_deck/tests.rs`, `Placement`, `GroupMember`, `show.rs`, `snap.rs`, `patch_export.rs`, `Object`, `EffectKind`?**
  _High betweenness centrality (0.105) - this node is a cross-community bridge._
- **Should `library_panel.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.0931174089068826 - nodes in this community are weakly interconnected._
- **Why does `t()` connect `t` to `library_panel.rs`, `discord.rs`, `dialog.rs`, `programmer.rs`, `props.rs`, `i18n/mod.rs`, `mapping/mod.rs`, `media.rs`, `Theme`, `replace_dialog.rs`, `viz/library.rs`, `window.rs`, `Clip`, `measure.rs`, `.marker_lane`, `app/src/profiles.rs`, `fx_ui.rs`, `file_dialog.rs`, `missing_audio.rs`, `outline.rs`, `t`, `TimelineView`, `FixtureAction`, `scene_grid.rs`, `Calibrate`, `deck.rs`, `DmxCraftApp`, `changelog.rs`, `.show`, `scene_props.rs`, `AppState`, `Venue`, `stage.rs`, `color_picker.rs`, `settings.rs`, `control/timeline.rs`, `fader.rs`, `titlebar.rs`, `Dialog<'a>`, `viz/mod.rs`, `select_all`, `plain`, `scene_import.rs`, `Quality`, `views/touch.rs`, `textures.rs`, `status.rs`, `layout.rs`, `views/sound.rs`, `audio_trigger_ui.rs`, `snap.rs`, `Designed`, `patch_export.rs`?**
  _High betweenness centrality (0.084) - this node is a cross-community bridge._