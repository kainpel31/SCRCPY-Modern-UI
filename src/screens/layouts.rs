use crate::types::*;
use eframe::egui;
use egui::Color32;

pub struct LayoutsScreen {
    editing_layout: Option<usize>,
    show_editor: bool,
    drag_state: Option<DragState>,
}

struct DragState {
    mapping_id: Uuid,
    start_pos: egui::Pos2,
    offset: egui::Vec2,
}

impl LayoutsScreen {
    pub fn new() -> Self {
        Self {
            editing_layout: None,
            show_editor: false,
            drag_state: None,
        }
    }

    pub fn show(&mut self, ui: &mut egui::Ui, state: &mut AppState) {
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.add_space(16.0);

            // Header with game selector
            ui.horizontal(|ui| {
                ui.heading(egui::RichText::new("Layouts").size(28.0).strong());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .add_sized(
                            [140.0, 36.0],
                            egui::Button::new("➕ New Layout").fill(Color32::from_rgb(0, 120, 212)),
                        )
                        .clicked()
                    {
                        self.create_new_layout(state);
                    }
                });
            });

            ui.add_space(8.0);

            // Game selector
            if !state.game_profiles.is_empty() {
                egui::ComboBox::from_label("")
                    .selected_text(
                        state
                            .selected_game
                            .map_or("Select game...".to_string(), |i| {
                                state.game_profiles[i].name.clone()
                            }),
                    )
                    .show_ui(ui, |ui| {
                        for (i, game) in state.game_profiles.iter().enumerate() {
                            ui.selectable_value(&mut state.selected_game, Some(i), &game.name);
                        }
                    });
            } else {
                ui.label(
                    egui::RichText::new(
                        "No games detected. Launch a game from the Mirror tab first.",
                    )
                    .size(14.0)
                    .color(Color32::from_rgb(140, 140, 160)),
                );
                ui.add_space(16.0);
                if ui
                    .add_sized(
                        [200.0, 36.0],
                        egui::Button::new("➕ Add Game Manually")
                            .fill(Color32::from_rgb(0, 120, 212)),
                    )
                    .clicked()
                {
                    self.add_game_manually(state);
                }
            }

            ui.add_space(16.0);
            ui.separator();
            ui.add_space(16.0);

            if let Some(game_index) = state.selected_game {
                if let Some(game) = state.game_profiles.get_mut(game_index) {
                    self.show_game_layouts(ui, game, state);
                }
            }
        });

        // Editor overlay
        if self.show_editor {
            self.show_layout_editor(ui.ctx(), state);
        }
    }

    fn show_game_layouts(&mut self, ui: &mut egui::Ui, game: &mut GameProfile, state: &AppState) {
        ui.label(
            egui::RichText::new(format!("Layouts for {}", game.name))
                .size(18.0)
                .strong(),
        );
        ui.add_space(12.0);

        // Layout slots (3 slots: On Foot, Driving, Flying)
        let slot_names = ["On Foot", "Driving", "Flying"];
        let slot_icons = ["🚶", "🚗", "✈️"];
        let slot_hotkeys = ["F1", "F2", "F3"];

        for slot in 0..3 {
            let layout_opt = game.layouts[slot].clone();
            let is_active = game.active_layout == slot;
            let is_pro_slot = slot >= 2; // Pro features for slots 2+ (Driving, Flying)

            egui::Frame::none()
                .fill(if is_active {
                    Color32::from_rgb(0, 80, 160)
                } else {
                    Color32::from_rgb(28, 28, 36)
                })
                .stroke(egui::Stroke::new(
                    if is_active { 2.0 } else { 1.0 },
                    if is_active {
                        Color32::from_rgb(0, 180, 255)
                    } else {
                        Color32::from_rgb(50, 50, 70)
                    },
                ))
                .corner_radius(10.0)
                .inner_margin(egui::Margin::symmetric(16.0, 14.0))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        // Slot indicator
                        let text_color = if is_active {
                            Color32::WHITE
                        } else {
                            Color32::from_rgb(0, 180, 255)
                        };
                        ui.label(
                            egui::RichText::new(slot_icons[slot])
                                .size(24.0)
                                .color(text_color),
                        );
                        ui.add_space(12.0);

                        // Layout info
                        ui.vertical(|ui| {
                            let title_color = if is_active {
                                Color32::WHITE
                            } else {
                                Color32::WHITE
                            };
                            let title = layout_opt.as_ref().map_or_else(
                                || format!("Layout {} — {}", slot + 1, slot_names[slot]),
                                |l| format!("{} — {}", l.name, slot_names[slot]),
                            );
                            ui.label(
                                egui::RichText::new(title)
                                    .size(16.0)
                                    .strong()
                                    .color(title_color),
                            );

                            if let Some(layout) = &layout_opt {
                                ui.label(
                                    egui::RichText::new(format!(
                                        "{} keys • Sensitivity: {:.1}",
                                        layout.key_mappings.len(),
                                        layout.sensitivity
                                    ))
                                    .size(12.0)
                                    .color(if is_active {
                                        Color32::from_rgb(200, 220, 255)
                                    } else {
                                        Color32::from_rgb(140, 140, 160)
                                    }),
                                );
                            } else {
                                ui.label(
                                    egui::RichText::new("No layout yet • Click to create")
                                        .size(12.0)
                                        .color(Color32::from_rgb(100, 100, 120)),
                                );
                            }

                            // Hotkey indicator
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new(format!("Hotkey: {}", slot_hotkeys[slot]))
                                        .size(11.0)
                                        .color(Color32::from_rgb(120, 120, 140)),
                                );
                                if is_pro_slot {
                                    ui.add_space(8.0);
                                    ui.label(
                                        egui::RichText::new("💎 Pro")
                                            .size(11.0)
                                            .color(Color32::from_rgb(255, 180, 0))
                                            .strong(),
                                    );
                                }
                            });
                        });

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if is_active {
                                if ui
                                    .add_sized(
                                        [100.0, 32.0],
                                        egui::Button::new("Active ✓")
                                            .fill(Color32::from_rgb(0, 160, 100)),
                                    )
                                    .clicked()
                                {}
                            } else {
                                if ui
                                    .add_sized([100.0, 32.0], egui::Button::new("Activate"))
                                    .clicked()
                                {
                                    game.active_layout = slot;
                                }
                            }

                            ui.add_space(8.0);

                            if layout_opt.is_some() {
                                if ui
                                    .add_sized([100.0, 32.0], egui::Button::new("✏️ Edit"))
                                    .clicked()
                                {
                                    self.editing_layout = Some(slot);
                                    self.show_editor = true;
                                }
                                ui.add_space(8.0);
                                if ui
                                    .add_sized([100.0, 32.0], egui::Button::new("📋 Copy"))
                                    .clicked()
                                {
                                    // Copy layout code
                                }
                                ui.add_space(8.0);
                                if ui
                                    .add_sized(
                                        [100.0, 32.0],
                                        egui::Button::new("🗑 Delete")
                                            .fill(Color32::from_rgb(200, 60, 60)),
                                    )
                                    .clicked()
                                {
                                    game.layouts[slot] = None;
                                }
                            } else {
                                if ui
                                    .add_sized(
                                        [120.0, 32.0],
                                        egui::Button::new("➕ Create")
                                            .fill(Color32::from_rgb(0, 120, 212)),
                                    )
                                    .clicked()
                                {
                                    self.editing_layout = Some(slot);
                                    self.show_editor = true;
                                }
                            }
                        });
                    });
                });

            ui.add_space(8.0);
        }

        ui.add_space(24.0);
        ui.separator();
        ui.add_space(16.0);

        // Templates section
        ui.label(
            egui::RichText::new("Quick Start Templates")
                .size(18.0)
                .strong(),
        );
        ui.add_space(12.0);

        let templates = [
            (
                LayoutTemplate::OnFoot,
                "🚶 On Foot",
                "WASD move, mouse aim, Space jump, Shift sprint, Ctrl crouch",
            ),
            (
                LayoutTemplate::Driving,
                "🚗 Driving",
                "WASD drive, Space brake, Shift boost, Ctrl handbrake",
            ),
            (
                LayoutTemplate::Flying,
                "✈️ Flying",
                "WASD fly, Space ascend, Ctrl descend, Shift boost",
            ),
            (
                LayoutTemplate::MOBA,
                "🎯 MOBA",
                "QWER abilities, Right-click move, A attack-move, Space center camera",
            ),
            (
                LayoutTemplate::FPS,
                "🔫 FPS",
                "WASD move, mouse aim, Left-click shoot, Right-click aim, Shift run",
            ),
            (
                LayoutTemplate::BattleRoyale,
                "🏆 Battle Royale",
                "WASD move, mouse aim, Tab inventory, M map, B buy menu",
            ),
            (
                LayoutTemplate::Racing,
                "🏁 Racing",
                "WASD/Arrows steer, Space brake, Shift nitro, Ctrl drift",
            ),
            (
                LayoutTemplate::Custom,
                "✨ Custom",
                "Start from blank layout",
            ),
        ];

        egui::Grid::new("templates_grid")
            .num_columns(4)
            .spacing([12.0, 12.0])
            .show(ui, |ui| {
                for (i, (template, name, desc)) in templates.iter().enumerate() {
                    let is_pro = matches!(
                        template,
                        LayoutTemplate::MOBA
                            | LayoutTemplate::FPS
                            | LayoutTemplate::BattleRoyale
                            | LayoutTemplate::Racing,
                    );

                    egui::Frame::none()
                        .fill(Color32::from_rgb(28, 28, 36))
                        .stroke(egui::Stroke::new(1.0, Color32::from_rgb(50, 50, 70)))
                        .corner_radius(10.0)
                        .inner_margin(egui::Margin::symmetric(16.0, 14.0))
                        .show(ui, |ui| {
                            ui.vertical(|ui| {
                                ui.label(egui::RichText::new(name).size(14.0).strong());
                                ui.add_space(4.0);
                                ui.label(
                                    egui::RichText::new(desc)
                                        .size(11.0)
                                        .color(Color32::from_rgb(140, 140, 160)),
                                );
                                if is_pro {
                                    ui.add_space(4.0);
                                    ui.label(
                                        egui::RichText::new("💎 Pro")
                                            .size(11.0)
                                            .color(Color32::from_rgb(255, 180, 0))
                                            .strong(),
                                    );
                                }
                            });
                        });

                    if (i + 1) % 4 == 0 {
                        ui.end_row();
                    }
                }
            });
    }

    fn create_new_layout(&mut self, state: &mut AppState) {
        if let Some(game_index) = state.selected_game {
            if let Some(game) = state.game_profiles.get_mut(game_index) {
                // Find first empty slot
                for slot in 0..3 {
                    if game.layouts[slot].is_none() {
                        self.editing_layout = Some(slot);
                        self.show_editor = true;
                        return;
                    }
                }
                // All slots full, replace first
                self.editing_layout = Some(0);
                self.show_editor = true;
            }
        }
    }

    fn add_game_manually(&self, state: &mut AppState) {
        state.game_profiles.push(GameProfile {
            name: "New Game".to_string(),
            package_name: "com.example.game".to_string(),
            ..Default::default()
        });
        state.selected_game = Some(state.game_profiles.len() - 1);
    }

    fn show_layout_editor(&mut self, ctx: &egui::Context, state: &mut AppState) {
        egui::Window::new("Layout Editor")
            .id(egui::Id::new("layout_editor"))
            .default_size([1000.0, 700.0])
            .resizable(true)
            .show(ctx, |ui| {
                if let Some(slot) = self.editing_layout {
                    if let Some(game_index) = state.selected_game {
                        if let Some(game) = state.game_profiles.get_mut(game_index) {
                            let layout = game.layouts[slot].get_or_insert_with(|| Layout {
                                name: format!("Layout {}", slot + 1),
                                template: Some(LayoutTemplate::Custom),
                                ..Default::default()
                            });

                            self.render_editor(ui, layout, state);
                        }
                    }
                }
            });
    }

    fn render_editor(&mut self, ui: &mut egui::Ui, layout: &mut Layout, state: &AppState) {
        ui.horizontal(|ui| {
            ui.heading(egui::RichText::new("Layout Editor").size(24.0).strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .add_sized(
                        [100.0, 32.0],
                        egui::Button::new("💾 Save").fill(Color32::from_rgb(0, 160, 100)),
                    )
                    .clicked()
                {
                    layout.updated_at = chrono::Utc::now();
                    self.show_editor = false;
                    self.editing_layout = None;
                }
                ui.add_space(8.0);
                if ui
                    .add_sized(
                        [100.0, 32.0],
                        egui::Button::new("✕ Cancel").fill(Color32::from_rgb(200, 60, 60)),
                    )
                    .clicked()
                {
                    self.show_editor = false;
                    self.editing_layout = None;
                }
            });
        });

        ui.add_space(8.0);
        ui.separator();
        ui.add_space(12.0);

        // Layout properties
        egui::Grid::new("layout_props")
            .num_columns(2)
            .spacing([12.0, 8.0])
            .show(ui, |ui| {
                ui.label("Name:");
                ui.text_edit_singleline(&mut layout.name);
                ui.end_row();

                ui.label("Description:");
                ui.text_edit_multiline(&mut layout.description);
                ui.end_row();

                ui.label("Sensitivity:");
                ui.add(egui::Slider::new(&mut layout.sensitivity, 0.1..=5.0).text("x"));
                ui.end_row();

                ui.label("Orientation:");
                egui::ComboBox::from_id_salt("orientation")
                    .selected_text(format!("{:?}", layout.orientation))
                    .show_ui(ui, |ui| {
                        ui.selectable_value(
                            &mut layout.orientation,
                            Orientation::Portrait,
                            "Portrait",
                        );
                        ui.selectable_value(
                            &mut layout.orientation,
                            Orientation::Landscape,
                            "Landscape",
                        );
                    });
                ui.end_row();
            });

        ui.add_space(16.0);
        ui.separator();
        ui.add_space(12.0);

        // Key mappings list
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Key Mappings").size(18.0).strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .add_sized(
                        [120.0, 32.0],
                        egui::Button::new("➕ Add Key").fill(Color32::from_rgb(0, 120, 212)),
                    )
                    .clicked()
                {
                    layout.key_mappings.push(KeyMapping {
                        key_name: "New Key".to_string(),
                        action_type: ActionType::Tap,
                        position: egui::pos2(100.0, 100.0),
                        ..Default::default()
                    });
                }
            });
        });

        ui.add_space(8.0);

        egui::ScrollArea::vertical()
            .max_height(300.0)
            .show(ui, |ui| {
                let mut to_remove = None;
                for (index, mapping) in layout.key_mappings.iter_mut().enumerate() {
                    egui::Frame::none()
                        .fill(Color32::from_rgb(28, 28, 36))
                        .stroke(egui::Stroke::new(1.0, Color32::from_rgb(50, 50, 70)))
                        .corner_radius(8.0)
                        .inner_margin(egui::Margin::symmetric(12.0, 10.0))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                // Drag handle
                                ui.label(
                                    egui::RichText::new("⋮⋮")
                                        .size(14.0)
                                        .color(Color32::from_rgb(100, 100, 120)),
                                );
                                ui.add_space(8.0);

                                // Key name
                                ui.text_edit_singleline(&mut mapping.key_name)
                                    .desired_width(120.0);
                                ui.add_space(8.0);

                                // Action type
                                egui::ComboBox::from_id_salt(format!("action_{}", index))
                                    .selected_text(format!("{:?}", mapping.action_type))
                                    .width(100.0)
                                    .show_ui(ui, |ui| {
                                        ui.selectable_value(
                                            &mut mapping.action_type,
                                            ActionType::Tap,
                                            "Tap",
                                        );
                                        ui.selectable_value(
                                            &mut mapping.action_type,
                                            ActionType::Swipe,
                                            "Swipe",
                                        );
                                        ui.selectable_value(
                                            &mut mapping.action_type,
                                            ActionType::Hold,
                                            "Hold",
                                        );
                                        ui.selectable_value(
                                            &mut mapping.action_type,
                                            ActionType::Drag,
                                            "Drag",
                                        );
                                        ui.selectable_value(
                                            &mut mapping.action_type,
                                            ActionType::Pinch,
                                            "Pinch",
                                        );
                                        ui.selectable_value(
                                            &mut mapping.action_type,
                                            ActionType::Scroll,
                                            "Scroll",
                                        );
                                        ui.selectable_value(
                                            &mut mapping.action_type,
                                            ActionType::Macro,
                                            "Macro",
                                        );
                                        ui.selectable_value(
                                            &mut mapping.action_type,
                                            ActionType::Chord,
                                            "Chord",
                                        );
                                    });
                                ui.add_space(8.0);

                                // Position
                                ui.label("X:");
                                ui.add(
                                    egui::DragValue::new(&mut mapping.position.x)
                                        .speed(1.0)
                                        .suffix("px"),
                                );
                                ui.label("Y:");
                                ui.add(
                                    egui::DragValue::new(&mut mapping.position.y)
                                        .speed(1.0)
                                        .suffix("px"),
                                );
                                ui.add_space(8.0);

                                // Size
                                ui.label("W:");
                                ui.add(
                                    egui::DragValue::new(&mut mapping.size.x)
                                        .speed(1.0)
                                        .suffix("px"),
                                );
                                ui.label("H:");
                                ui.add(
                                    egui::DragValue::new(&mut mapping.size.y)
                                        .speed(1.0)
                                        .suffix("px"),
                                );
                                ui.add_space(8.0);

                                // Opacity
                                ui.label("Opacity:");
                                ui.add(egui::Slider::new(&mut mapping.opacity, 0.1..=1.0).text(""));
                                ui.add_space(8.0);

                                // Label
                                ui.text_edit_singleline(&mut mapping.label)
                                    .desired_width(80.0);
                                ui.add_space(8.0);

                                // Delete
                                if ui
                                    .add_sized(
                                        [28.0, 28.0],
                                        egui::Button::new("🗑").fill(Color32::from_rgb(200, 60, 60)),
                                    )
                                    .clicked()
                                {
                                    to_remove = Some(index);
                                }
                            });
                        });
                    ui.add_space(4.0);
                }

                if let Some(index) = to_remove {
                    layout.key_mappings.remove(index);
                }
            });

        ui.add_space(16.0);
        ui.separator();
        ui.add_space(12.0);

        // Visual preview
        ui.label(
            egui::RichText::new("Preview (drag to position)")
                .size(16.0)
                .strong(),
        );
        ui.add_space(8.0);

        let preview_size = egui::vec2(400.0, 700.0);
        let (rect, response) = ui.allocate_exact_size(preview_size, egui::Sense::drag());

        // Draw phone frame
        let painter = ui.painter();
        painter.rect_stroke(
            rect.expand(10.0),
            egui::CornerRadius::same(20.0),
            egui::Stroke::new(3.0, Color32::from_rgb(60, 60, 80)),
        );

        // Draw key mappings
        for mapping in &layout.key_mappings {
            let pos = rect.min + mapping.position;
            let key_rect = egui::Rect::from_min_size(pos, mapping.size);

            painter.rect_filled(
                key_rect,
                egui::CornerRadius::same(8.0),
                Color32::from_rgba_premultiplied(0, 180, 255, (mapping.opacity * 255.0) as u8),
            );

            painter.rect_stroke(
                key_rect,
                egui::CornerRadius::same(8.0),
                egui::Stroke::new(2.0, Color32::from_rgb(0, 220, 255)),
            );

            if !mapping.label.is_empty() {
                painter.text(
                    key_rect.center(),
                    egui::Align2::CENTER_CENTER,
                    &mapping.label,
                    egui::FontId::proportional(12.0),
                    Color32::WHITE,
                );
            }
        }

        // Handle drag
        if response.dragged() {
            // Find which key is being dragged and update position
            // Simplified - would need more complex hit testing
        }
    }
}

impl Default for LayoutsScreen {
    fn default() -> Self {
        Self::new()
    }
}
