use std::sync::mpsc::{Receiver, Sender};
use std::time::{Duration, Instant};

use eframe::egui::epaint::text::{LayoutJob, TextWrapping};
use eframe::egui::{
    self, Color32, CornerRadius, FontId, Id, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2,
};
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
use winit::platform::windows::WindowExtWindows;

use crate::config::{self, Config, State};
use crate::media::{Cmd, Snapshot, Source};

pub const WIDTH: f32 = 320.0;
pub const HEIGHT: f32 = 96.0;

const ACCENT: Color32 = Color32::from_rgb(255, 219, 77);
const ICON: Color32 = Color32::from_rgb(245, 245, 248);
const INK: Color32 = Color32::from_rgb(22, 22, 26);

const TEXT_LEFT: f32 = 16.0;
const TEXT_TOP: f32 = 11.0;
const SUB_TOP: f32 = 31.0;
const BTN_Y: f32 = 67.0;
const BTN_DX: f32 = 56.0;
const BTN_R: f32 = 18.0;
const CLOSE_SIZE: f32 = 24.0;

pub struct MiniPlayerApp {
    rx: Receiver<Snapshot>,
    cmd_tx: Sender<Cmd>,
    snap: Snapshot,
    config: Config,
    visible: bool,
    /// Менеджер хоткея держим живым, иначе регистрация снимется.
    _hotkey_manager: Option<GlobalHotKeyManager>,
    hotkey_id: Option<u32>,
    hotkey_error: Option<String>,
    started: Instant,
    last_pos: Option<[i32; 2]>,
    last_pos_change: Instant,
    saved_pos: Option<[i32; 2]>,
}

impl MiniPlayerApp {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        config: Config,
        rx: Receiver<Snapshot>,
        cmd_tx: Sender<Cmd>,
    ) -> Self {
        cc.egui_ctx.set_theme(egui::Theme::Dark);
        if let Some(window) = cc.winit_window() {
            // На Windows тень для окон без заголовка добавляет линию сверху.
            window.set_undecorated_shadow(false);
        }

        let mut hotkey_manager = None;
        let mut hotkey_id = None;
        let mut hotkey_error = None;
        match config::parse_hotkey(&config.hotkey) {
            None => {
                hotkey_error = Some(format!("неверный хоткей «{}» в config.json", config.hotkey))
            }
            Some(hk) => match GlobalHotKeyManager::new() {
                Err(e) => hotkey_error = Some(format!("хоткей недоступен: {e}")),
                Ok(m) => match m.register(hk) {
                    Ok(()) => {
                        hotkey_id = Some(hk.id());
                        hotkey_manager = Some(m);
                    }
                    Err(_) => {
                        hotkey_error =
                            Some(format!("хоткей {} занят другой программой", config.hotkey))
                    }
                },
            },
        }

        Self {
            rx,
            cmd_tx,
            snap: Snapshot::default(),
            visible: !config.hide_on_start,
            config,
            _hotkey_manager: hotkey_manager,
            hotkey_id,
            hotkey_error,
            started: Instant::now(),
            last_pos: None,
            last_pos_change: Instant::now(),
            saved_pos: None,
        }
    }

    fn set_visible(&mut self, ctx: &egui::Context, v: bool) {
        self.visible = v;
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(v));
    }

    fn source(&self) -> Option<&Source> {
        self.snap.source.as_ref()
    }

    /// Заголовок, подзаголовок и цвет подзаголовка.
    fn texts(&self) -> (String, String, Color32) {
        let warn = Color32::from_rgb(255, 176, 84);
        if self.hotkey_error.is_some() && self.started.elapsed() < Duration::from_secs(12) {
            if let Some(err) = &self.hotkey_error {
                return ("Хоткей не работает".to_string(), err.clone(), warn);
            }
        }
        let Some(source) = self.source() else {
            return (
                "Ничего не играет".to_string(),
                "Запусти Яндекс Музыку в Firefox".to_string(),
                dim(150),
            );
        };
        let title = if source.title.trim().is_empty() {
            "Без названия".to_string()
        } else {
            source.title.clone()
        };
        let artist = source.artist.clone();
        let color = if artist.is_empty() {
            dim(150)
        } else {
            dim(175)
        };
        (title, artist, color)
    }
}

impl eframe::App for MiniPlayerApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        // Полностью прозрачный фон окна: рисуем только скруглённую плашку.
        [0.0, 0.0, 0.0, 0.0]
    }

    /// Логика тикает и тогда, когда окно скрыто (eframe вызывает logic вместо ui).
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Глобальный хоткей.
        while let Ok(ev) = GlobalHotKeyEvent::receiver().try_recv() {
            if Some(ev.id) == self.hotkey_id && ev.state == HotKeyState::Pressed {
                if ctx.input(|i| i.viewport().minimized.unwrap_or(false)) {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                } else {
                    self.set_visible(ctx, !self.visible);
                }
            }
        }

        // Свежие данные о треке.
        while let Ok(s) = self.rx.try_recv() {
            self.snap = s;
        }

        // Просыпаемся регулярно: чтобы ловить хоткей и обновлять трек.
        ctx.request_repaint_after(Duration::from_millis(80));

        // Запоминаем позицию окна, когда перетаскивание закончилось.
        if self.visible {
            if let Some(r) = ctx.input(|i| i.viewport().outer_rect) {
                let pos = [r.min.x.round() as i32, r.min.y.round() as i32];
                if self.last_pos != Some(pos) {
                    self.last_pos = Some(pos);
                    self.last_pos_change = Instant::now();
                }
                if self.saved_pos != self.last_pos
                    && self.last_pos_change.elapsed() >= Duration::from_millis(350)
                {
                    self.saved_pos = self.last_pos;
                    config::save_state(&State {
                        x: Some(pos[0]),
                        y: Some(pos[1]),
                    });
                }
            }
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let full = ui.max_rect();
        let painter = ui.painter();

        // --- фон: полупрозрачная скруглённая плашка ---
        let bg_rect = full.shrink(0.5);
        let alpha = (self.config.opacity.clamp(0.1, 1.0) * 255.0).round() as u8;
        painter.rect_filled(
            bg_rect,
            CornerRadius::same(18),
            with_alpha(Color32::from_rgb(20, 20, 24), alpha),
        );
        painter.rect_stroke(
            bg_rect,
            CornerRadius::same(18),
            Stroke::new(1.0, with_alpha(Color32::WHITE, 30)),
            StrokeKind::Inside,
        );

        // --- перетаскивание за любую точку и ПКМ = скрыть ---
        let bg = ui.interact(full, Id::unique("panel_bg"), Sense::click_and_drag());
        if bg.drag_started() {
            ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
        }

        // --- тексты ---
        let (title, subtitle, sub_color) = self.texts();
        let max_w = WIDTH - TEXT_LEFT - 70.0;
        let title_galley = truncated(painter, &title, 15.5, max_w);
        painter.galley(
            Pos2::new(TEXT_LEFT, TEXT_TOP),
            title_galley,
            with_alpha(ICON, 245),
        );
        if !subtitle.is_empty() {
            let sub_galley = truncated(painter, &subtitle, 12.5, max_w);
            painter.galley(Pos2::new(TEXT_LEFT, SUB_TOP), sub_galley, sub_color);
        }

        // --- кнопки управления ---
        let enabled = self.source().is_some();
        let cy = BTN_Y;
        let cx = WIDTH / 2.0;
        let sense = if enabled {
            Sense::click()
        } else {
            Sense::hover()
        };

        // Назад
        let c_prev = Pos2::new(cx - BTN_DX, cy);
        let r_prev = ui.interact(
            Rect::from_center_size(c_prev, Vec2::splat(42.0)),
            Id::unique("btn_prev"),
            sense,
        );
        if r_prev.hovered() && enabled {
            painter.circle_filled(c_prev, BTN_R, with_alpha(Color32::WHITE, 20));
        }
        let icon_color = if enabled {
            with_alpha(ICON, 235)
        } else {
            with_alpha(ICON, 80)
        };
        draw_prev(painter, c_prev, icon_color);

        // Пуск/пауза
        let c_play = Pos2::new(cx, cy);
        let r_play = ui.interact(
            Rect::from_center_size(c_play, Vec2::splat(46.0)),
            Id::unique("btn_play"),
            sense,
        );
        let circle = if enabled {
            ACCENT
        } else {
            with_alpha(ACCENT, 70)
        };
        painter.circle_filled(c_play, BTN_R, circle);
        if r_play.hovered() && enabled {
            painter.circle_filled(c_play, BTN_R, with_alpha(Color32::WHITE, 26));
        }
        if self.source().is_some_and(|source| source.playing) {
            draw_pause(painter, c_play, INK);
        } else {
            draw_play(painter, c_play, INK);
        }

        // Вперёд
        let c_next = Pos2::new(cx + BTN_DX, cy);
        let r_next = ui.interact(
            Rect::from_center_size(c_next, Vec2::splat(42.0)),
            Id::unique("btn_next"),
            sense,
        );
        if r_next.hovered() && enabled {
            painter.circle_filled(c_next, BTN_R, with_alpha(Color32::WHITE, 20));
        }
        draw_next(painter, c_next, icon_color);

        if enabled {
            if r_prev.clicked() {
                let _ = self.cmd_tx.send(Cmd::Prev);
            }
            if r_play.clicked() {
                let _ = self.cmd_tx.send(Cmd::Toggle);
            }
            if r_next.clicked() {
                let _ = self.cmd_tx.send(Cmd::Next);
            }
        }

        // --- свернуть и закрыть; появляются при наведении на плашку ---
        let minimize_center = Pos2::new(WIDTH - 43.0, 15.0);
        let minimize_rect = Rect::from_center_size(minimize_center, Vec2::splat(CLOSE_SIZE));
        let r_minimize = ui.interact(minimize_rect, Id::unique("btn_minimize"), Sense::click());
        let x_center = Pos2::new(WIDTH - 15.0, 15.0);
        let x_rect = Rect::from_center_size(x_center, Vec2::splat(CLOSE_SIZE));
        let r_close = ui.interact(x_rect, Id::unique("btn_close"), Sense::click());
        let pointer_inside = ctx
            .input(|i| i.pointer.hover_pos())
            .is_some_and(|p| full.contains(p));
        if pointer_inside || r_close.hovered() {
            if r_minimize.hovered() {
                painter.circle_filled(minimize_center, 11.0, with_alpha(Color32::WHITE, 22));
            }
            let minimize_color = if r_minimize.hovered() {
                with_alpha(ICON, 240)
            } else {
                with_alpha(ICON, 110)
            };
            draw_minimize(painter, minimize_center, minimize_color);
            if r_close.hovered() {
                painter.circle_filled(x_center, 11.0, with_alpha(Color32::WHITE, 22));
            }
            let col = if r_close.hovered() {
                with_alpha(ICON, 240)
            } else {
                with_alpha(ICON, 110)
            };
            draw_close(painter, x_center, col);
        }

        if r_close.clicked() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        } else if r_minimize.clicked() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
        } else if bg.secondary_clicked() {
            self.set_visible(&ctx, false);
        }
    }
}

// ---------- вспомогательное ----------

fn with_alpha(c: Color32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a)
}

fn dim(alpha: u8) -> Color32 {
    with_alpha(ICON, alpha)
}

fn truncated(
    painter: &egui::Painter,
    text: &str,
    size: f32,
    max_width: f32,
) -> std::sync::Arc<egui::Galley> {
    let mut job =
        LayoutJob::simple_singleline(text.to_owned(), FontId::proportional(size), Color32::WHITE);
    job.wrap = TextWrapping {
        max_width,
        max_rows: 1,
        break_anywhere: true,
        overflow_character: Some('…'),
    };
    painter.layout_job(job)
}

fn triangle(painter: &egui::Painter, pts: [Pos2; 3], color: Color32) {
    painter.add(egui::Shape::convex_polygon(
        pts.to_vec(),
        color,
        Stroke::NONE,
    ));
}

fn draw_prev(painter: &egui::Painter, c: Pos2, color: Color32) {
    painter.rect_filled(
        Rect::from_min_max(
            Pos2::new(c.x - 8.5, c.y - 7.0),
            Pos2::new(c.x - 6.0, c.y + 7.0),
        ),
        CornerRadius::same(1),
        color,
    );
    triangle(
        painter,
        [
            Pos2::new(c.x + 6.0, c.y - 7.0),
            Pos2::new(c.x + 6.0, c.y + 7.0),
            Pos2::new(c.x - 4.5, c.y),
        ],
        color,
    );
}

fn draw_next(painter: &egui::Painter, c: Pos2, color: Color32) {
    painter.rect_filled(
        Rect::from_min_max(
            Pos2::new(c.x + 6.0, c.y - 7.0),
            Pos2::new(c.x + 8.5, c.y + 7.0),
        ),
        CornerRadius::same(1),
        color,
    );
    triangle(
        painter,
        [
            Pos2::new(c.x - 6.0, c.y - 7.0),
            Pos2::new(c.x - 6.0, c.y + 7.0),
            Pos2::new(c.x + 4.5, c.y),
        ],
        color,
    );
}

fn draw_play(painter: &egui::Painter, c: Pos2, color: Color32) {
    triangle(
        painter,
        [
            Pos2::new(c.x - 4.0, c.y - 7.5),
            Pos2::new(c.x - 4.0, c.y + 7.5),
            Pos2::new(c.x + 7.0, c.y),
        ],
        color,
    );
}

fn draw_pause(painter: &egui::Painter, c: Pos2, color: Color32) {
    for left in [c.x - 6.0, c.x + 2.0] {
        painter.rect_filled(
            Rect::from_min_max(Pos2::new(left, c.y - 7.0), Pos2::new(left + 4.0, c.y + 7.0)),
            CornerRadius::ZERO,
            color,
        );
    }
}

fn draw_close(painter: &egui::Painter, c: Pos2, color: Color32) {
    let s = 4.2;
    let stroke = Stroke::new(1.6, color);
    painter.line_segment(
        [Pos2::new(c.x - s, c.y - s), Pos2::new(c.x + s, c.y + s)],
        stroke,
    );
    painter.line_segment(
        [Pos2::new(c.x + s, c.y - s), Pos2::new(c.x - s, c.y + s)],
        stroke,
    );
}

fn draw_minimize(painter: &egui::Painter, c: Pos2, color: Color32) {
    painter.line_segment(
        [
            Pos2::new(c.x - 4.2, c.y + 3.0),
            Pos2::new(c.x + 4.2, c.y + 3.0),
        ],
        Stroke::new(1.6, color),
    );
}
