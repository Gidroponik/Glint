//! Окно «Фон»: снимок кладётся на градиент с полями, скруглением и тенью.
//! Слева — превью итоговой картинки, справа — настройки.

use crate::backdrop::{self, Backdrop, PRESETS, Ratio};
use crate::export::Rendered;
use crate::theme::{self, icon};
use crate::{Action, AppState, capture, win};
use gpui::prelude::*;
use gpui::{
    App, Bounds, Context, Corners, CursorStyle, Div, FocusHandle, FontWeight, KeyDownEvent,
    MouseButton, MouseDownEvent, MouseMoveEvent, Pixels, RenderImage, SharedString,
    TitlebarOptions, Window, WindowBounds, WindowOptions, canvas, div, point, px, rgb, rgba, size,
};
use std::sync::Arc;

/// Ширина панели настроек и её внутренние отступы.
const PANEL_W: f32 = 304.0;
const PAD: f32 = 18.0;
/// Высота шапки над превью и подписи под ним.
const HEADER_H: f32 = 46.0;
const FOOTER_H: f32 = 34.0;
/// Поля вокруг превью.
const STAGE_PAD: f32 = 26.0;
/// Диаметр ручки ползунка.
const KNOB: f32 = 14.0;
/// Образцы фонов: столбцов в списке и размер одного образца.
const SWATCH_COLS: usize = 5;
const SWATCH_GAP: f32 = 7.0;
const SWATCH_H: f32 = 34.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Param {
    Padding,
    Inset,
    Radius,
    Shadow,
}

pub struct Studio {
    /// Снимок в полном разрешении — из него собирается итог.
    shot: Arc<Rendered>,
    /// Тот же снимок, уменьшенный под превью.
    small: Rendered,
    opts: Backdrop,
    preview: Option<Arc<RenderImage>>,
    swatches: Vec<Arc<RenderImage>>,
    focus: FocusHandle,
    /// Ползунок, который сейчас тянут.
    drag: Option<Param>,
}

/// RenderImage хранит пиксели в BGRA.
fn to_image(mut img: Rendered) -> Option<Arc<RenderImage>> {
    for px in img.rgba.chunks_exact_mut(4) {
        px.swap(0, 2);
    }
    let buffer = image::RgbaImage::from_raw(img.w, img.h, img.rgba)?;
    Some(Arc::new(RenderImage::new(vec![image::Frame::new(buffer)])))
}

/// Картинка во весь элемент со скруглёнными углами.
fn picture(image: Arc<RenderImage>, radius: f32) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let _ = window.paint_image(bounds, Corners::all(px(radius)), image.clone(), 0, false);
        },
    )
    .size_full()
}

/// Открывает окно фона для готового снимка (уже с аннотациями).
pub fn open(shot: Rendered, cx: &mut App) {
    if shot.w == 0 || shot.h == 0 {
        return;
    }
    let mon = capture::monitor_under_cursor();
    let s = mon.scale;
    // Окно занимает большую часть монитора, но не больше удобного размера.
    let (mw, mh) = (mon.w as f32 / s, mon.h as f32 / s);
    let (w, h) = ((mw * 0.86).clamp(760.0, 1220.0).min(mw), (mh * 0.84).clamp(600.0, 780.0).min(mh));
    let (pw, ph) = ((w * s).round() as i32, (h * s).round() as i32);
    let offscreen = cfg!(debug_assertions) && std::env::var_os("GLINT_OFFSCREEN").is_some();
    let x = if offscreen { -30000 } else { mon.x + (mon.w as i32 - pw) / 2 };
    let y = mon.y + (mon.h as i32 - ph) / 2;

    // Превью: снимок уменьшается так, чтобы без полей целиком помещаться в отведённое место.
    let stage_w = (w - PANEL_W - 3.0 - STAGE_PAD * 2.0) * s;
    let stage_h = (h - HEADER_H - FOOTER_H - 2.0 - STAGE_PAD * 2.0) * s;
    let k = (stage_w / shot.w as f32).min(stage_h / shot.h as f32).min(1.0);
    let small = shrink(&shot, k);
    let swatch_w = (PANEL_W - PAD * 2.0 - SWATCH_GAP * (SWATCH_COLS - 1) as f32) / SWATCH_COLS as f32;
    let swatches: Vec<Arc<RenderImage>> = (0..PRESETS.len())
        .filter_map(|i| {
            to_image(backdrop::swatch(i, (swatch_w * s).round() as u32, (SWATCH_H * s).round() as u32))
        })
        .collect();
    let opts = cx.global::<AppState>().settings.backdrop;
    let shot = Arc::new(shot);

    let opened = cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds {
                origin: point(px(x as f32 / s), px(y as f32 / s)),
                size: size(px(w), px(h)),
            })),
            titlebar: Some(TitlebarOptions {
                title: Some("Glint Background".into()),
                appears_transparent: false,
                traffic_light_position: None,
            }),
            show: false,
            focus: !offscreen,
            is_resizable: false,
            display_id: crate::display_for(&mon, cx),
            ..Default::default()
        },
        move |window, cx| {
            // окно могут закрыть и системно (Alt+F4, панель задач) — настройки всё равно сохраняем
            window.on_window_should_close(cx, |_, cx| {
                cx.global::<AppState>().settings.save();
                true
            });
            let view = cx.new(|cx| {
                let mut this = Studio {
                    shot,
                    small,
                    opts,
                    preview: None,
                    swatches,
                    focus: cx.focus_handle(),
                    drag: None,
                };
                this.rebuild(window);
                this
            });
            window.focus(&view.read(cx).focus);
            view
        },
    );
    if let Ok(handle) = opened {
        crate::after_open(handle, cx, move |hwnd| {
            win::make_frameless(hwnd, x, y, pw, ph, true, !offscreen);
            win::round_corners(hwnd);
        });
    }
}

/// Уменьшает снимок в `k` раз (k ≤ 1).
fn shrink(shot: &Rendered, k: f32) -> Rendered {
    let (w, h) = (
        ((shot.w as f32 * k).round() as u32).max(1),
        ((shot.h as f32 * k).round() as u32).max(1),
    );
    let view = image::ImageBuffer::<image::Rgba<u8>, &[u8]>::from_raw(shot.w, shot.h, &shot.rgba[..]);
    match view {
        Some(view) if (w, h) != (shot.w, shot.h) => {
            let small = image::imageops::thumbnail(&view, w, h);
            Rendered { w, h, rgba: small.into_raw() }
        }
        _ => Rendered { w: shot.w, h: shot.h, rgba: shot.rgba.clone() },
    }
}

impl Studio {
    /// Пересобирает превью по текущим настройкам.
    fn rebuild(&mut self, window: &mut Window) {
        if let Some(old) = self.preview.take() {
            let _ = window.drop_image(old);
        }
        self.preview = to_image(backdrop::compose(&self.small, &self.opts));
    }

    fn change(&mut self, window: &mut Window, cx: &mut Context<Self>, f: impl FnOnce(&mut Backdrop)) {
        let before = self.opts;
        f(&mut self.opts);
        if self.opts != before {
            cx.global_mut::<AppState>().settings.backdrop = self.opts;
            self.rebuild(window);
            cx.notify();
        }
    }

    fn value(&self, p: Param) -> f32 {
        match p {
            Param::Padding => self.opts.padding,
            Param::Inset => self.opts.inset,
            Param::Radius => self.opts.radius,
            Param::Shadow => self.opts.shadow,
        }
    }

    /// Ставит ползунок по положению мыши в окне.
    fn slide(&mut self, p: Param, mouse_x: Pixels, window: &mut Window, cx: &mut Context<Self>) {
        // панель прижата к правому краю окна, внутри рамки в один пиксель
        let track_x = f32::from(window.viewport_size().width) - 1.0 - PANEL_W + PAD;
        let track_w = PANEL_W - PAD * 2.0;
        let v = ((f32::from(mouse_x) - track_x - KNOB / 2.0) / (track_w - KNOB)).clamp(0.0, 1.0);
        // шаг в один процент — значения не «дрожат» и легко повторяются
        let v = (v * 100.0).round() / 100.0;
        self.change(window, cx, |o| match p {
            Param::Padding => o.padding = v,
            Param::Inset => o.inset = v,
            Param::Radius => o.radius = v,
            Param::Shadow => o.shadow = v,
        });
    }

    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        cx.global::<AppState>().settings.save();
        for image in self.preview.take().into_iter().chain(self.swatches.drain(..)) {
            let _ = window.drop_image(image);
        }
        window.remove_window();
    }

    /// Собирает картинку в полном разрешении и отдаёт её: в буфер обмена или в файл.
    fn finish(&mut self, action: Action, window: &mut Window, cx: &mut Context<Self>) {
        let (shot, opts) = (self.shot.clone(), self.opts);
        self.close(window, cx);
        cx.spawn(async move |_, cx| {
            let img = cx
                .background_executor()
                .spawn(async move { backdrop::compose(&shot, &opts) })
                .await;
            let _ = cx.update(|cx| crate::deliver(img, action, cx));
        })
        .detach();
    }

    fn on_key(&mut self, ev: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let key = ev.keystroke.key.as_str();
        // Esc, как и Enter, копирует результат: закрыть без копирования — крестиком.
        if key == "escape" || key == "enter" {
            self.finish(Action::Copy, window, cx);
        } else if ev.keystroke.modifiers.control {
            // по коду клавиши, чтобы работало в любой раскладке
            if win::vk_down(0x43) {
                self.finish(Action::Copy, window, cx);
            } else if win::vk_down(0x53) {
                self.finish(Action::Save, window, cx);
            }
        }
    }

    fn slider(&self, p: Param, title: &'static str, cx: &Context<Self>) -> Div {
        let v = self.value(p);
        let track_w = PANEL_W - PAD * 2.0;
        let knob_x = (v * (track_w - KNOB)).round();
        div()
            .flex()
            .flex_col()
            .gap(px(3.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .text_size(px(12.5))
                    .child(title)
                    .child(
                        div()
                            .text_size(px(11.5))
                            .text_color(rgb(theme::MUTED))
                            .child(SharedString::from(format!("{}", (v * 100.0).round() as i32))),
                    ),
            )
            .child(
                div()
                    .relative()
                    .h(px(18.0))
                    .w(px(track_w))
                    .cursor(CursorStyle::PointingHand)
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, ev: &MouseDownEvent, window, cx| {
                            cx.stop_propagation();
                            window.focus(&this.focus);
                            this.drag = Some(p);
                            this.slide(p, ev.position.x, window, cx);
                        }),
                    )
                    .child(
                        div()
                            .absolute()
                            .top(px(7.0))
                            .left_0()
                            .w(px(track_w))
                            .h(px(4.0))
                            .rounded_full()
                            .bg(rgb(0x2A2A2A)),
                    )
                    .child(
                        div()
                            .absolute()
                            .top(px(7.0))
                            .left_0()
                            .w(px(knob_x + KNOB / 2.0))
                            .h(px(4.0))
                            .rounded_full()
                            .bg(rgb(theme::WHITE)),
                    )
                    .child(
                        div()
                            .absolute()
                            .top(px(2.0))
                            .left(px(knob_x))
                            .size(px(KNOB))
                            .rounded_full()
                            .bg(rgb(theme::WHITE))
                            .shadow(theme::glow()),
                    ),
            )
    }
}

fn label(text: &'static str) -> Div {
    div()
        .text_size(px(10.5))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(0x6A6A6A))
        .child(text)
}

impl Render for Studio {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let opts = self.opts;
        let out = backdrop::layout(self.shot.w, self.shot.h, &opts);

        // --- образцы фонов
        let swatch_w = (PANEL_W - PAD * 2.0 - SWATCH_GAP * (SWATCH_COLS - 1) as f32) / SWATCH_COLS as f32;
        let swatches = self.swatches.iter().enumerate().map(|(i, image)| {
            let active = opts.background == i;
            div()
                .w(px(swatch_w))
                .h(px(SWATCH_H))
                .flex_none()
                .relative()
                .cursor(CursorStyle::PointingHand)
                .child(picture(image.clone(), 7.0))
                .child(
                    // обводка поверх образца: белая у выбранного, едва заметная у остальных
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full()
                        .rounded(px(7.0))
                        .when(active, |d| d.border_2().border_color(rgb(theme::WHITE)).shadow(theme::glow()))
                        .when(!active, |d| {
                            d.border_1()
                                .border_color(rgba(0xFFFFFF26))
                                .hover(|s| s.border_color(rgba(0xFFFFFF99)))
                        }),
                )
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, window, cx| {
                        this.change(window, cx, |o| o.background = i);
                    }),
                )
        });

        // --- соотношение сторон
        let ratios = Ratio::ALL.into_iter().map(|r| {
            let active = opts.ratio == r;
            div()
                .w(px(54.0))
                .h(px(26.0))
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .rounded(px(6.0))
                .text_size(px(11.5))
                .font_weight(FontWeight::SEMIBOLD)
                .cursor(CursorStyle::PointingHand)
                .when(active, |d| d.bg(rgb(theme::WHITE)).text_color(rgb(theme::INK)).shadow(theme::glow()))
                .when(!active, |d| {
                    d.text_color(rgb(theme::MUTED))
                        .border_1()
                        .border_color(rgb(theme::BORDER))
                        .hover(|s| s.bg(rgb(theme::PANEL_HI)).text_color(rgb(theme::TEXT)))
                })
                .child(r.title())
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, window, cx| this.change(window, cx, |o| o.ratio = r)),
                )
        });

        // --- положение снимка на фоне: сетка 3 × 3
        let cells = (0u8..9).map(|i| {
            let active = opts.align == i;
            div()
                .size(px(24.0))
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .rounded(px(5.0))
                .cursor(CursorStyle::PointingHand)
                .hover(|s| s.bg(rgb(theme::PANEL_HI)))
                .child(
                    div()
                        .rounded(px(2.0))
                        .when(active, |d| d.size(px(12.0)).bg(rgb(theme::WHITE)).shadow(theme::glow()))
                        .when(!active, |d| d.size(px(6.0)).bg(rgb(0x4A4A4A))),
                )
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, window, cx| this.change(window, cx, |o| o.align = i)),
                )
        });

        let button = |primary: bool| {
            div()
                .h(px(36.0))
                .flex()
                .items_center()
                .justify_center()
                .gap(px(7.0))
                .rounded(px(9.0))
                .text_size(px(13.0))
                .font_weight(FontWeight::SEMIBOLD)
                .cursor(CursorStyle::PointingHand)
                .when(primary, |d| {
                    d.bg(rgb(theme::WHITE))
                        .text_color(rgb(theme::INK))
                        .shadow(theme::glow())
                        .hover(|s| s.bg(rgb(theme::WHITE_HOVER)))
                })
                .when(!primary, |d| {
                    d.border_1()
                        .border_color(rgb(theme::BORDER))
                        .hover(|s| s.bg(rgb(theme::PANEL_HI)))
                })
        };

        let panel = div()
            .w(px(PANEL_W))
            .h_full()
            .flex_none()
            .flex()
            .flex_col()
            .px(px(PAD))
            .pb(px(PAD))
            .bg(rgb(theme::PANEL))
            .child(
                // шапка панели: сброс настроек и закрытие
                div()
                    .h(px(HEADER_H))
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_between()
                    .child(label("BACKGROUND"))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(10.0))
                            .child(
                                div()
                                    .text_size(px(11.5))
                                    .text_color(rgb(theme::MUTED))
                                    .cursor(CursorStyle::PointingHand)
                                    .hover(|s| s.text_color(rgb(theme::WHITE)))
                                    .child("Reset")
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _, window, cx| {
                                            cx.stop_propagation();
                                            this.change(window, cx, |o| {
                                                *o = Backdrop { background: o.background, ..Backdrop::default() }
                                            });
                                        }),
                                    ),
                            )
                            .child(
                                div()
                                    .size(px(26.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded_full()
                                    .border_1()
                                    .border_color(rgb(theme::BORDER))
                                    .cursor(CursorStyle::PointingHand)
                                    .hover(|s| s.bg(rgb(0x2A2A2A)))
                                    .child(icon("close").size(px(12.0)).text_color(rgb(theme::TEXT)))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _, window, cx| {
                                            cx.stop_propagation();
                                            this.close(window, cx);
                                        }),
                                    ),
                            ),
                    ),
            )
            .child(div().flex().flex_wrap().gap(px(SWATCH_GAP)).children(swatches))
            .child(
                div()
                    .pt(px(16.0))
                    .flex()
                    .flex_col()
                    .gap(px(9.0))
                    .child(self.slider(Param::Padding, "Padding", cx))
                    .child(self.slider(Param::Inset, "Inset", cx))
                    .child(self.slider(Param::Radius, "Corner radius", cx))
                    .child(self.slider(Param::Shadow, "Shadow", cx)),
            )
            .child(
                div()
                    .pt(px(16.0))
                    .flex()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(8.0))
                            .child(label("RATIO"))
                            .child(div().w(px(174.0)).flex().flex_wrap().gap(px(6.0)).children(ratios)),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .items_end()
                            .gap(px(8.0))
                            .child(label("POSITION"))
                            .child(
                                div()
                                    .w(px(80.0))
                                    .p(px(3.0))
                                    .flex()
                                    .flex_wrap()
                                    .rounded(px(8.0))
                                    .border_1()
                                    .border_color(rgb(theme::BORDER))
                                    .children(cells),
                            ),
                    ),
            )
            .child(div().flex_1())
            .child(
                div()
                    .flex()
                    .gap(px(8.0))
                    .child(
                        button(false)
                            .w(px(96.0))
                            .child(icon("save").size(px(14.0)).text_color(rgb(theme::TEXT)))
                            .child("Save")
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _, window, cx| this.finish(Action::Save, window, cx)),
                            ),
                    )
                    .child(
                        button(true)
                            .flex_1()
                            .child(icon("copy").size(px(14.0)).text_color(rgb(theme::INK)))
                            .child("Copy")
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _, window, cx| this.finish(Action::Copy, window, cx)),
                            ),
                    ),
            )
            .child(
                div()
                    .pt(px(9.0))
                    .text_size(px(11.0))
                    .text_color(rgb(0x6A6A6A))
                    .child("Enter or Esc copies  ·  Ctrl+S saves"),
            );

        // --- превью
        let preview = self.preview.clone();
        let stage = canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                let Some(image) = preview.clone() else { return };
                let s = image.size(0);
                let (iw, ih) = (s.width.0 as f32, s.height.0 as f32);
                let (bw, bh) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
                // вписываем целиком, но не крупнее, чем пиксель в пиксель
                let k = (bw / iw).min(bh / ih).min(1.0 / window.scale_factor());
                let (w, h) = ((iw * k).round(), (ih * k).round());
                let at = point(
                    bounds.origin.x + px(((bw - w) / 2.0).round()),
                    bounds.origin.y + px(((bh - h) / 2.0).round()),
                );
                let _ = window.paint_image(
                    Bounds { origin: at, size: size(px(w), px(h)) },
                    Corners::default(),
                    image,
                    0,
                    false,
                );
            },
        )
        .size_full();

        let left = div()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .child(
                // за шапку окно можно перетаскивать
                div()
                    .h(px(HEADER_H))
                    .flex_none()
                    .px(px(PAD))
                    .flex()
                    .items_center()
                    .gap(px(9.0))
                    .on_mouse_down(MouseButton::Left, |_, window, _| {
                        if let Some(hwnd) = win::hwnd_of(window) {
                            win::begin_drag(hwnd);
                        }
                    })
                    .child(icon("backdrop").size(px(16.0)).text_color(rgb(theme::TEXT)))
                    .child(div().text_size(px(13.5)).font_weight(FontWeight::SEMIBOLD).child("Background")),
            )
            .child(div().flex_1().min_h_0().p(px(STAGE_PAD)).child(stage))
            .child(
                div()
                    .h(px(FOOTER_H))
                    .flex_none()
                    .flex()
                    .justify_center()
                    .text_size(px(11.5))
                    .text_color(rgb(theme::MUTED))
                    .child(SharedString::from(format!("{} × {} px", out.w, out.h))),
            );

        div()
            .size_full()
            .flex()
            .bg(rgb(theme::BG))
            .border_1()
            .border_color(rgba(0xFFFFFF2E))
            .font_family(theme::UI_FONT)
            .text_color(rgb(theme::TEXT))
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key))
            .on_mouse_move(cx.listener(|this, ev: &MouseMoveEvent, window, cx| {
                let Some(p) = this.drag else { return };
                if ev.pressed_button == Some(MouseButton::Left) {
                    this.slide(p, ev.position.x, window, cx);
                } else {
                    this.drag = None;
                }
            }))
            .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, _| this.drag = None))
            // клик в любом месте окна возвращает ему ввод с клавиатуры
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, _| window.focus(&this.focus)),
            )
            .child(left)
            .child(div().w(px(1.0)).h_full().flex_none().bg(rgb(theme::BORDER)))
            .child(panel)
    }
}
