//! Фон под снимок: градиент, поля, рамка, скругление и тень.
//!
//! Все размеры задаются долями от «характерного размера» снимка — среднего геометрического
//! его сторон. Поэтому одни и те же настройки одинаково смотрятся и на маленькой вырезке,
//! и на снимке всего 4K-экрана, а уменьшенное превью повторяет итог в полном разрешении.

use crate::export::Rendered;
use serde::{Deserialize, Serialize};

/// Настройки фона. Ползунки — в диапазоне 0..1.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(default)]
pub struct Backdrop {
    /// Номер фона в `PRESETS`.
    pub background: usize,
    /// Поля вокруг снимка.
    pub padding: f32,
    /// Рамка цвета самого снимка между его краем и скруглением.
    pub inset: f32,
    pub radius: f32,
    pub shadow: f32,
    pub ratio: Ratio,
    /// Положение снимка на фоне: строка × 3 + столбец, 4 — по центру.
    pub align: u8,
}

impl Default for Backdrop {
    fn default() -> Self {
        Self {
            background: 0,
            padding: 0.35,
            inset: 0.0,
            radius: 0.22,
            shadow: 0.55,
            ratio: Ratio::Auto,
            align: 4,
        }
    }
}

/// Соотношение сторон итоговой картинки.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ratio {
    /// По размеру снимка с полями.
    Auto,
    R16x9,
    R3x2,
    R4x3,
    R1x1,
    R9x16,
}

impl Ratio {
    pub const ALL: [Ratio; 6] =
        [Ratio::Auto, Ratio::R16x9, Ratio::R3x2, Ratio::R4x3, Ratio::R1x1, Ratio::R9x16];

    pub fn title(&self) -> &'static str {
        match self {
            Ratio::Auto => "Auto",
            Ratio::R16x9 => "16:9",
            Ratio::R3x2 => "3:2",
            Ratio::R4x3 => "4:3",
            Ratio::R1x1 => "1:1",
            Ratio::R9x16 => "9:16",
        }
    }

    /// Ширина, делённая на высоту.
    fn value(&self) -> Option<f32> {
        Some(match self {
            Ratio::Auto => return None,
            Ratio::R16x9 => 16.0 / 9.0,
            Ratio::R3x2 => 1.5,
            Ratio::R4x3 => 4.0 / 3.0,
            Ratio::R1x1 => 1.0,
            Ratio::R9x16 => 9.0 / 16.0,
        })
    }
}

/// Цветное пятно градиента: центр (в долях холста), радиус, цвет и сила.
struct Blob(f32, f32, f32, u32, f32);

/// Фон: плавный переход между двумя цветами под углом и размытые цветные пятна поверх.
pub struct Preset {
    from: u32,
    to: u32,
    /// Направление перехода в градусах: 0 — слева направо, 90 — сверху вниз.
    angle: f32,
    blobs: &'static [Blob],
}

pub const PRESETS: [Preset; 15] = [
    Preset {
        // Aurora
        from: 0x2A1B8F,
        to: 0x0E9AA7,
        angle: 35.0,
        blobs: &[
            Blob(0.12, 0.18, 0.42, 0x8B2FF5, 0.85),
            Blob(0.92, 0.22, 0.40, 0x19C8FF, 0.75),
            Blob(0.55, 1.02, 0.45, 0x2DF0A8, 0.65),
        ],
    },
    Preset {
        // Sunset
        from: 0xFF5E7E,
        to: 0xFFB45A,
        angle: 50.0,
        blobs: &[
            Blob(0.05, 0.95, 0.45, 0xB44BE0, 0.80),
            Blob(0.98, 0.05, 0.42, 0xFFE38A, 0.75),
            Blob(0.60, 0.55, 0.30, 0xFF6F91, 0.40),
        ],
    },
    Preset {
        // Ocean
        from: 0x1746D1,
        to: 0x5BB6FF,
        angle: 60.0,
        blobs: &[
            Blob(0.10, 0.05, 0.45, 0x3A27C9, 0.75),
            Blob(0.95, 0.95, 0.48, 0x25E0E6, 0.70),
            Blob(0.80, 0.15, 0.32, 0x0B6BFF, 0.55),
        ],
    },
    Preset {
        // Dusk
        from: 0x26386E,
        to: 0x5B3F8C,
        angle: 90.0,
        blobs: &[
            Blob(0.10, 1.00, 0.46, 0xFF5A36, 0.85),
            Blob(0.55, 1.10, 0.36, 0xFFA62B, 0.70),
            Blob(0.95, 0.10, 0.45, 0x2D9CFF, 0.65),
            Blob(0.05, 0.05, 0.38, 0x25C7F0, 0.45),
        ],
    },
    Preset {
        // Grape
        from: 0x3B1D6E,
        to: 0x240B45,
        angle: 45.0,
        blobs: &[
            Blob(0.15, 0.25, 0.42, 0x9A37F2, 0.85),
            Blob(0.90, 0.80, 0.45, 0xFF2D8E, 0.65),
            Blob(0.75, 0.05, 0.32, 0x4A2BFF, 0.70),
        ],
    },
    Preset {
        // Meadow
        from: 0x1FA36B,
        to: 0x7ED957,
        angle: 30.0,
        blobs: &[
            Blob(0.05, 0.10, 0.45, 0x0E7C86, 0.80),
            Blob(0.95, 0.90, 0.42, 0xF2E85C, 0.70),
            Blob(0.85, 0.10, 0.36, 0x35C9A5, 0.55),
        ],
    },
    Preset {
        // Ember
        from: 0x3A0D2E,
        to: 0x8C1C13,
        angle: 55.0,
        blobs: &[
            Blob(0.90, 0.95, 0.46, 0xFF7A1A, 0.85),
            Blob(0.10, 0.10, 0.40, 0x6A1B9A, 0.60),
            Blob(0.60, 0.40, 0.28, 0xE5383B, 0.45),
        ],
    },
    Preset {
        // Lagoon
        from: 0x12C2B0,
        to: 0x3F8CFF,
        angle: 40.0,
        blobs: &[
            Blob(0.05, 0.90, 0.44, 0x4BF0C0, 0.75),
            Blob(0.95, 0.10, 0.44, 0x6A5CFF, 0.70),
        ],
    },
    Preset {
        // Peach
        from: 0xFFD7C2,
        to: 0xFFE9D6,
        angle: 45.0,
        blobs: &[
            Blob(0.05, 0.90, 0.48, 0xFF9E9E, 0.80),
            Blob(0.95, 0.10, 0.45, 0xFFC872, 0.65),
            Blob(0.90, 0.95, 0.36, 0xF7A8D8, 0.55),
        ],
    },
    Preset {
        // Candy
        from: 0xFF8FB8,
        to: 0xC9A7FF,
        angle: 35.0,
        blobs: &[
            Blob(0.05, 0.05, 0.42, 0xFFC36B, 0.70),
            Blob(0.95, 0.95, 0.46, 0x7AB8FF, 0.75),
            Blob(0.90, 0.10, 0.30, 0xFF6FD8, 0.50),
        ],
    },
    Preset {
        // Mint
        from: 0xBDF3E0,
        to: 0xD9F1FF,
        angle: 45.0,
        blobs: &[
            Blob(0.05, 0.95, 0.46, 0x86E3CE, 0.80),
            Blob(0.95, 0.05, 0.44, 0xA9C9FF, 0.75),
            Blob(0.95, 0.95, 0.34, 0xFFF1B5, 0.55),
        ],
    },
    Preset {
        // Sky
        from: 0x9CCBFF,
        to: 0xE6F0FF,
        angle: 90.0,
        blobs: &[
            Blob(0.10, 0.05, 0.46, 0x6FA8FF, 0.75),
            Blob(0.95, 0.95, 0.42, 0xFFD9EC, 0.70),
        ],
    },
    Preset {
        // Graphite
        from: 0x1D1F24,
        to: 0x3A3D45,
        angle: 50.0,
        blobs: &[
            Blob(0.90, 0.05, 0.45, 0x5A606E, 0.65),
            Blob(0.05, 0.95, 0.40, 0x0B0C0F, 0.70),
        ],
    },
    Preset {
        // Snow
        from: 0xFFFFFF,
        to: 0xE9ECF2,
        angle: 90.0,
        blobs: &[],
    },
    Preset {
        // Night
        from: 0x000000,
        to: 0x14151A,
        angle: 90.0,
        blobs: &[],
    },
];

pub fn preset(index: usize) -> &'static Preset {
    &PRESETS[index.min(PRESETS.len() - 1)]
}

fn linear(c: u32) -> [f32; 3] {
    [16, 8, 0].map(|shift| (((c >> shift) & 0xFF) as f32 / 255.0).powf(2.2))
}

fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t)
}

/// Градиент, посчитанный на редкой сетке: между узлами цвет интерполируется.
/// Переходы плавные, так что разницы с попиксельным расчётом не видно, а работы в сотни раз меньше.
struct Grid {
    step: f32,
    cols: usize,
    /// Цвета узлов в sRGB, 0..255.
    nodes: Vec<[f32; 3]>,
}

impl Grid {
    fn new(p: &Preset, w: usize, h: usize) -> Self {
        let step = (w.min(h) as f32 / 24.0).clamp(2.0, 16.0);
        let cols = (w as f32 / step).ceil() as usize + 2;
        let rows = (h as f32 / step).ceil() as usize + 2;
        // Пятна круглые в пикселях, а не в долях холста: поправка на соотношение сторон.
        let side = w.max(h) as f32;
        let (ax, ay) = (w as f32 / side, h as f32 / side);
        let (from, to) = (linear(p.from), linear(p.to));
        let (dx, dy) = (p.angle.to_radians().cos(), p.angle.to_radians().sin());
        let span = (dx.abs() * ax + dy.abs() * ay).max(1e-3);
        let blobs: Vec<([f32; 3], &Blob)> = p.blobs.iter().map(|b| (linear(b.3), b)).collect();
        let mut nodes = Vec::with_capacity(cols * rows);
        for j in 0..rows {
            let v = j as f32 * step / h as f32;
            for i in 0..cols {
                let u = i as f32 * step / w as f32;
                let t = (((u - 0.5) * ax * dx + (v - 0.5) * ay * dy) / span + 0.5).clamp(0.0, 1.0);
                // смешиваем в линейном свете — так переходы между цветами не «грязнеют»
                let mut c = mix(from, to, t * t * (3.0 - 2.0 * t));
                for (color, b) in &blobs {
                    let d2 = ((u - b.0) * ax).powi(2) + ((v - b.1) * ay).powi(2);
                    c = mix(c, *color, b.4 * (-d2 / (2.0 * b.2 * b.2)).exp());
                }
                nodes.push(c.map(|x| x.max(0.0).powf(1.0 / 2.2) * 255.0));
            }
        }
        Self { step, cols, nodes }
    }

    /// Заливает строку `y` холста (RGBA) фоном.
    fn fill_row(&self, row: &mut [u8], y: usize) {
        let gy = y as f32 / self.step;
        let (j, fy) = (gy as usize, gy.fract());
        let (top, bottom) = (&self.nodes[j * self.cols..], &self.nodes[(j + 1) * self.cols..]);
        for (x, px) in row.chunks_exact_mut(4).enumerate() {
            let gx = x as f32 / self.step;
            let (i, fx) = (gx as usize, gx.fract());
            let a = mix(top[i], top[i + 1], fx);
            let b = mix(bottom[i], bottom[i + 1], fx);
            let c = mix(a, b, fy);
            px[0] = (c[0] + 0.5) as u8;
            px[1] = (c[1] + 0.5) as u8;
            px[2] = (c[2] + 0.5) as u8;
            px[3] = 255;
        }
    }
}

/// Только фон, без снимка — для образцов в списке фонов.
pub fn swatch(index: usize, w: u32, h: u32) -> Rendered {
    let (cw, ch) = (w.max(1) as usize, h.max(1) as usize);
    let grid = Grid::new(preset(index), cw, ch);
    let mut rgba = vec![0u8; cw * ch * 4];
    for (y, row) in rgba.chunks_exact_mut(cw * 4).enumerate() {
        grid.fill_row(row, y);
    }
    Rendered { w: cw as u32, h: ch as u32, rgba }
}

/// Где что лежит на итоговой картинке, в пикселях.
#[derive(Debug, Clone, PartialEq)]
pub struct Layout {
    pub w: u32,
    pub h: u32,
    /// Рамка со скруглёнными углами: левый верхний и правый нижний (не включая) углы.
    pub frame: (i32, i32, i32, i32),
    /// Ширина рамки вокруг снимка.
    pub inset: i32,
    /// Радиусы углов рамки: левый верхний, правый верхний, правый нижний, левый нижний.
    pub radii: [f32; 4],
    shadow_sigma: f32,
    shadow_dy: f32,
    shadow_alpha: f32,
}

/// Наибольшая сторона итоговой картинки: больше не даём вырасти даже при узком соотношении.
const MAX_SIDE: f32 = 12000.0;

pub fn layout(w: u32, h: u32, o: &Backdrop) -> Layout {
    let unit = (w as f32 * h as f32).sqrt().max(1.0);
    let part = |v: f32, max: f32| (v.clamp(0.0, 1.0) * max * unit).round();
    let pad = part(o.padding, 0.22) as i32;
    let inset = part(o.inset, 0.06) as i32;
    let (fw, fh) = (w as i32 + inset * 2, h as i32 + inset * 2);
    let radius = (o.radius.clamp(0.0, 1.0) * 0.07 * unit).min(fw.min(fh) as f32 / 2.0);
    let (col, row) = ((o.align.min(8) % 3) as i32, (o.align.min(8) / 3) as i32);
    // У края, к которому прижат снимок, поля нет: снимок касается границы картинки.
    let (pad_l, pad_r) = (if col == 0 { 0 } else { pad }, if col == 2 { 0 } else { pad });
    let (pad_t, pad_b) = (if row == 0 { 0 } else { pad }, if row == 2 { 0 } else { pad });
    let (mut cw, mut ch) = (fw + pad_l + pad_r, fh + pad_t + pad_b);
    let (mut x, mut y) = (pad_l, pad_t);
    if let Some(target) = o.ratio.value() {
        // Недостающее до нужного соотношения место добавляем со стороны, противоположной прижатию.
        let share = |extra: i32, pos: i32| match pos {
            0 => 0,
            1 => extra / 2,
            _ => extra,
        };
        if (cw as f32) < ch as f32 * target {
            let wide = ((ch as f32 * target).round().min(MAX_SIDE) as i32).max(cw);
            x += share(wide - cw, col);
            cw = wide;
        } else {
            let tall = ((cw as f32 / target).round().min(MAX_SIDE) as i32).max(ch);
            y += share(tall - ch, row);
            ch = tall;
        }
    }
    let frame = (x, y, x + fw, y + fh);
    // Угол, лежащий на границе картинки, не скругляем: иначе из-под него торчал бы фон.
    let (left, top, right, bottom) = (frame.0 == 0, frame.1 == 0, frame.2 == cw, frame.3 == ch);
    let r = |edge_a: bool, edge_b: bool| if edge_a || edge_b { 0.0 } else { radius };
    let s = o.shadow.clamp(0.0, 1.0);
    let sigma = (0.008 + 0.034 * s) * unit;
    Layout {
        w: cw as u32,
        h: ch as u32,
        frame,
        inset,
        radii: [r(left, top), r(right, top), r(right, bottom), r(left, bottom)],
        shadow_sigma: sigma,
        shadow_dy: sigma * 0.55,
        shadow_alpha: if s > 0.0 { 0.18 + 0.47 * s } else { 0.0 },
    }
}

/// Расстояние от точки до прямоугольника со скруглёнными углами (отрицательное — внутри).
fn distance(px: f32, py: f32, r: (f32, f32, f32, f32), radii: &[f32; 4]) -> f32 {
    let (hw, hh) = ((r.2 - r.0) / 2.0, (r.3 - r.1) / 2.0);
    let (qx, qy) = (px - (r.0 + hw), py - (r.1 + hh));
    let radius = match (qx < 0.0, qy < 0.0) {
        (true, true) => radii[0],
        (false, true) => radii[1],
        (false, false) => radii[2],
        (true, false) => radii[3],
    };
    let (dx, dy) = (qx.abs() - (hw - radius), qy.abs() - (hh - radius));
    dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0) - radius
}

/// Сколько пикселей вглубь снимка смотрим, выбирая цвет края.
const EDGE_DEPTH: usize = 7;

/// Цвет края снимка в точке `(x, y)`: медиана по яркости нескольких пикселей вглубь
/// (`dx`, `dy` — шаг внутрь). Тонкая рамка окна (1–3 px) на самом краю так не попадает
/// в отступ — берётся цвет того, что за ней.
fn edge_sample(img: &Rendered, x: usize, y: usize, dx: isize, dy: isize) -> [u8; 3] {
    let room = if dx != 0 { img.w } else { img.h } as usize;
    let n = EDGE_DEPTH.min(room).max(1);
    let mut px = [[0u8; 3]; EDGE_DEPTH];
    for (k, slot) in px.iter_mut().enumerate().take(n) {
        let xx = (x as isize + dx * k as isize) as usize;
        let yy = (y as isize + dy * k as isize) as usize;
        let o = (yy * img.w as usize + xx) * 4;
        *slot = [img.rgba[o], img.rgba[o + 1], img.rgba[o + 2]];
    }
    let px = &mut px[..n];
    px.sort_unstable_by_key(|c| c[0] as u32 * 2 + c[1] as u32 * 5 + c[2] as u32);
    px[n / 2]
}

/// Тонкая обводка по краю снимка: например, линия, которой Windows 11 обводит окна,
/// и скруглённые углы окна, за которыми виден рабочий стол. Когда включён отступ (inset),
/// её закрывает продолжение снимка — иначе между снимком и отступом оставалась бы чужая полоса.
#[derive(Default, Clone, Copy, Debug, PartialEq)]
struct Rim {
    top: i32,
    bottom: i32,
    left: i32,
    right: i32,
    /// Радиус скругления углов окна (0 — углы прямые).
    corner: i32,
}

/// Самая толстая обводка, которую ещё считаем рамкой окна, а не содержимым.
const RIM_MAX: usize = 3;

fn color_diff(a: [i32; 3], b: [i32; 3]) -> i32 {
    (a[0] - b[0]).abs() + (a[1] - b[1]).abs() + (a[2] - b[2]).abs()
}

/// Обводка одного края: толщина, её цвет и цвет того, что за ней.
/// `at(i, k)` — пиксель в точке `i` вдоль края на глубине `k` внутрь.
fn rim_side(along: usize, depth: usize, at: impl Fn(usize, usize) -> [i32; 3]) -> (i32, [i32; 3], [i32; 3]) {
    if along < 24 || depth < 12 {
        return (0, [0; 3], [0; 3]);
    }
    // концы края не смотрим: там углы окна
    let (lo, hi) = (along / 8, along - along / 8);
    let step = ((hi - lo) / 64).max(1);
    let mean = |k: usize| {
        let pts: Vec<[i32; 3]> = (lo..hi).step_by(step).map(|i| at(i, k)).collect();
        let n = pts.len() as i32;
        let m = pts.iter().fold([0; 3], |a, p| [a[0] + p[0], a[1] + p[1], a[2] + p[2]]).map(|c| c / n);
        // линия однотонная, если почти все точки близки к среднему
        let close = pts.iter().filter(|p| color_diff(**p, m) <= 24).count();
        (m, close * 20 >= pts.len() * 19)
    };
    let (edge, uniform) = mean(0);
    let (inner, _) = mean(RIM_MAX + 3);
    if !uniform || color_diff(edge, inner) < 24 {
        return (0, edge, inner);
    }
    let mut t = 1;
    while t < RIM_MAX {
        let (c, uniform) = mean(t);
        if !uniform || color_diff(c, edge) > 24 {
            break;
        }
        t += 1;
    }
    (t as i32, edge, inner)
}

impl Rim {
    fn detect(img: &Rendered) -> Rim {
        let (w, h) = (img.w as usize, img.h as usize);
        let at = |x: usize, y: usize| {
            let o = (y * w + x) * 4;
            [img.rgba[o] as i32, img.rgba[o + 1] as i32, img.rgba[o + 2] as i32]
        };
        let (top, tb, ti) = rim_side(w, h, |i, k| at(i, k));
        let (bottom, bb, bi) = rim_side(w, h, |i, k| at(i, h - 1 - k));
        let (left, ..) = rim_side(h, w, |i, k| at(k, i));
        let (right, ..) = rim_side(h, w, |i, k| at(w - 1 - k, i));
        // Скругление окна: идём от угла по диагонали до линии обводки (или сразу до содержимого).
        let lim = 16.min(w / 4).min(h / 4);
        let walk = |edge: [i32; 3], inner: [i32; 3], x: usize, y: usize, sx: isize, sy: isize| {
            for k in 0..=lim {
                let p = at((x as isize + sx * k as isize) as usize, (y as isize + sy * k as isize) as usize);
                if color_diff(p, edge) <= 60 || color_diff(p, inner) <= 30 {
                    // точка дуги на диагонали отстоит от угла на 0.29 радиуса
                    return if k == 0 { 0 } else { ((k as f32 + 0.5) / 0.2929).round() as i32 };
                }
            }
            0
        };
        let mut corner = 0;
        if top > 0 && left > 0 {
            corner = corner.max(walk(tb, ti, 0, 0, 1, 1));
        }
        if top > 0 && right > 0 {
            corner = corner.max(walk(tb, ti, w - 1, 0, -1, 1));
        }
        if bottom > 0 && left > 0 {
            corner = corner.max(walk(bb, bi, 0, h - 1, 1, -1));
        }
        if bottom > 0 && right > 0 {
            corner = corner.max(walk(bb, bi, w - 1, h - 1, -1, -1));
        }
        Rim { top, bottom, left, right, corner: corner.min(48) }
    }

    /// Закрыта ли точка снимка `(x, y)` обводкой.
    fn covers(&self, x: i32, y: i32, w: i32, h: i32) -> bool {
        if y < self.top || y >= h - self.bottom || x < self.left || x >= w - self.right {
            return true;
        }
        let r = self.corner;
        if r == 0 {
            return false;
        }
        // расстояние от центра скругления в сторону угла
        let reach = |v: i32, len: i32| {
            if v < r {
                Some(r as f32 - (v as f32 + 0.5))
            } else if v >= len - r {
                Some(v as f32 + 0.5 - (len - r) as f32)
            } else {
                None
            }
        };
        let (Some(qx), Some(qy)) = (reach(x, w), reach(y, h)) else { return false };
        let t = self.top.max(self.bottom).max(self.left).max(self.right);
        qx.hypot(qy) > r as f32 - t as f32 - 1.0
    }
}

/// Цвета вдоль одного края снимка с накопленными суммами — для быстрого усреднения отрезков.
struct Profile {
    sums: Vec<[u32; 3]>,
}

impl Profile {
    /// `sample(i)` — цвет края в точке `i` из `len`. Точки у самых концов края берутся чуть
    /// дальше от угла (не ближе `margin`), чтобы не попасть на рамку соседнего края
    /// или на скруглённый угол окна.
    fn new(len: usize, margin: usize, sample: impl Fn(usize) -> [u8; 3]) -> Self {
        let m = margin.max(EDGE_DEPTH / 2).min(len.saturating_sub(1) / 2);
        let mut sums = Vec::with_capacity(len + 1);
        let mut acc = [0u32; 3];
        sums.push(acc);
        for i in 0..len {
            let c = sample(i.clamp(m, len - 1 - m));
            for k in 0..3 {
                acc[k] += c[k] as u32;
            }
            sums.push(acc);
        }
        Self { sums }
    }

    /// Средний цвет точек `i - r ..= i + r` (отрезок обрезается по концам края).
    fn at(&self, i: i32, r: i32) -> [f32; 3] {
        let n = self.sums.len() as i32 - 1;
        let a = (i - r).clamp(0, n - 1);
        let b = (i + r).clamp(0, n - 1) + 1;
        let (lo, hi) = (self.sums[a as usize], self.sums[b as usize]);
        let k = (b - a) as f32;
        [0, 1, 2].map(|c| (hi[c] - lo[c]) as f32 / k)
    }
}

/// Продолжение снимка за его края — им заполняется рамка (inset), так что она выглядит
/// частью снимка. Каждая точка рамки берёт цвет ближайшего места на краю; чем дальше от края,
/// тем шире усреднение вдоль него — мелкие детали не тянутся полосами, а цвет плавно течёт.
struct Extension {
    rim: Rim,
    ix0: i32,
    iy0: i32,
    w: i32,
    h: i32,
    top: Profile,
    bottom: Profile,
    left: Profile,
    right: Profile,
}

impl Extension {
    fn new(img: &Rendered, l: &Layout) -> Self {
        let (w, h) = (img.w as usize, img.h as usize);
        let rim = Rim::detect(img);
        let m = rim.corner as usize;
        Self {
            rim,
            ix0: l.frame.0 + l.inset,
            iy0: l.frame.1 + l.inset,
            w: w as i32,
            h: h as i32,
            top: Profile::new(w, m, |x| edge_sample(img, x, 0, 0, 1)),
            bottom: Profile::new(w, m, |x| edge_sample(img, x, h - 1, 0, -1)),
            left: Profile::new(h, m, |y| edge_sample(img, 0, y, 1, 0)),
            right: Profile::new(h, m, |y| edge_sample(img, w - 1, y, -1, 0)),
        }
    }

    /// Закрыта ли точка холста `(x, y)` обводкой снимка.
    fn covers(&self, x: i32, y: i32) -> bool {
        self.rim.covers(x - self.ix0, y - self.iy0, self.w, self.h)
    }

    /// Цвет рамки в точке холста `(x, y)`: за пределами снимка или на его обводке.
    fn color(&self, x: i32, y: i32) -> [f32; 3] {
        let (lx, ly) = (x - self.ix0, y - self.iy0);
        let outside = |v: i32, len: i32| if v < 0 { -v } else if v >= len { v - len + 1 } else { 0 };
        let (dx, dy) = (outside(lx, self.w), outside(ly, self.h));
        let (cx, cy) = (lx.clamp(0, self.w - 1), ly.clamp(0, self.h - 1));
        if dx == 0 && dy == 0 {
            // на обводке: цвет ближайшего края, в углу — смесь двух краёв
            let (nx, ny) = (lx.min(self.w - 1 - lx), ly.min(self.h - 1 - ly));
            let side = if lx < self.w / 2 { self.left.at(cy, 0) } else { self.right.at(cy, 0) };
            let end = if ly < self.h / 2 { self.top.at(cx, 0) } else { self.bottom.at(cx, 0) };
            return mix(side, end, (nx + 1) as f32 / (nx + ny + 2) as f32);
        }
        // ширина усреднения растёт с расстоянием от края
        let spread = |d: i32| d * 3 / 4;
        let above_below = |d: i32| {
            if ly < 0 { self.top.at(cx, spread(d)) } else { self.bottom.at(cx, spread(d)) }
        };
        let beside = |d: i32| {
            if lx < 0 { self.left.at(cy, spread(d)) } else { self.right.at(cy, spread(d)) }
        };
        match (dx > 0, dy > 0) {
            (false, _) => above_below(dy),
            (true, false) => beside(dx),
            // угол: смесь продолжений обоих краёв — к какому краю ближе, того и больше
            (true, true) => mix(beside(dx), above_below(dy), dy as f32 / (dx + dy) as f32),
        }
    }
}

/// Кладёт снимок на фон по настройкам `o`. Сам снимок не масштабируется.
pub fn compose(img: &Rendered, o: &Backdrop) -> Rendered {
    let l = layout(img.w, img.h, o);
    let (cw, ch) = (l.w as usize, l.h as usize);
    let grid = Grid::new(preset(o.background), cw, ch);
    let ext = (l.inset > 0 && img.w > 0 && img.h > 0).then(|| Extension::new(img, &l));
    let ext = ext.as_ref();
    let mut rgba = vec![0u8; cw * ch * 4];
    // Строки независимы — большие картинки собираем в несколько потоков.
    let threads = if cw * ch < 300_000 {
        1
    } else {
        std::thread::available_parallelism().map_or(4, |n| n.get()).min(8)
    };
    let band = ch.div_ceil(threads).max(1);
    std::thread::scope(|scope| {
        for (i, rows) in rgba.chunks_mut(band * cw * 4).enumerate() {
            let (grid, l) = (&grid, &l);
            scope.spawn(move || {
                for (j, row) in rows.chunks_exact_mut(cw * 4).enumerate() {
                    let y = i * band + j;
                    grid.fill_row(row, y);
                    shadow_row(row, y as i32, l);
                    frame_row(row, y as i32, img, l, ext);
                }
            });
        }
    });
    Rendered { w: l.w, h: l.h, rgba }
}

/// Насколько от края углы рамки отличаются от прямых: внутри этой зоны нужен попиксельный расчёт.
fn corner_zone(l: &Layout) -> i32 {
    let r = l.radii.iter().fold(0.0f32, |a, b| a.max(*b));
    if r > 0.0 { r.ceil() as i32 + 1 } else { 0 }
}

fn shadow_row(row: &mut [u8], y: i32, l: &Layout) {
    if l.shadow_alpha <= 0.0 {
        return;
    }
    let (fx0, fy0, fx1, fy1) = l.frame;
    let reach = (l.shadow_sigma * 3.5).ceil() as i32;
    let dy = l.shadow_dy;
    if (y as f32) < fy0 as f32 + dy - reach as f32 || y as f32 > fy1 as f32 + dy + reach as f32 {
        return;
    }
    let zone = corner_zone(l);
    // Там, где строку целиком закроет рамка, тень считать незачем.
    let covered = if y >= fy0 && y < fy1 {
        let z = if y < fy0 + zone || y >= fy1 - zone { zone } else { 0 };
        (fx0 + z, fx1 - z)
    } else {
        (0, 0)
    };
    let rect = (fx0 as f32, fy0 as f32 + dy, fx1 as f32, fy1 as f32 + dy);
    let cw = (row.len() / 4) as i32;
    for x in (fx0 - reach).max(0)..(fx1 + reach).min(cw) {
        if x >= covered.0 && x < covered.1 {
            continue;
        }
        let d = distance(x as f32 + 0.5, y as f32 + 0.5, rect, &l.radii);
        if d > l.shadow_sigma * 3.5 {
            continue;
        }
        // размытый край: логистическая кривая почти совпадает с гауссовым размытием
        let keep = 1.0 - l.shadow_alpha / (1.0 + (d * 1.7 / l.shadow_sigma).exp());
        let px = &mut row[x as usize * 4..x as usize * 4 + 3];
        for c in px {
            *c = (*c as f32 * keep + 0.5) as u8;
        }
    }
}

fn frame_row(row: &mut [u8], y: i32, img: &Rendered, l: &Layout, ext: Option<&Extension>) {
    let (fx0, fy0, fx1, fy1) = l.frame;
    if y < fy0 || y >= fy1 {
        return;
    }
    let (ix0, iy0) = (fx0 + l.inset, fy0 + l.inset);
    let (ix1, iy1) = (ix0 + img.w as i32, iy0 + img.h as i32);
    let zone = corner_zone(l);
    let corner = y < fy0 + zone || y >= fy1 - zone;
    let mx0 = if corner { (fx0 + zone).min(fx1) } else { fx0 };
    let mx1 = if corner { (fx1 - zone).max(mx0) } else { fx1 };
    let src_row = (y >= iy0 && y < iy1).then(|| {
        let o = (y - iy0) as usize * img.w as usize * 4;
        &img.rgba[o..o + img.w as usize * 4]
    });

    // Середина строки: рамка и снимок закрывают фон полностью.
    if let Some(ext) = ext {
        // на строках снимка рамка — только по бокам от него
        let (a, b) = match src_row {
            Some(_) => (ix0.clamp(mx0, mx1), ix1.clamp(mx0, mx1)),
            None => (mx1, mx1),
        };
        for x in (mx0..a).chain(b..mx1) {
            let c = ext.color(x, y);
            let px = &mut row[x as usize * 4..x as usize * 4 + 3];
            for i in 0..3 {
                px[i] = (c[i] + 0.5) as u8;
            }
        }
    }
    if let Some(src) = src_row {
        let (a, b) = (mx0.max(ix0), mx1.min(ix1));
        if a < b {
            row[a as usize * 4..b as usize * 4]
                .copy_from_slice(&src[(a - ix0) as usize * 4..(b - ix0) as usize * 4]);
        }
        // обводку окна по краю снимка закрывает продолжение снимка
        if let Some(ext) = ext.filter(|_| a < b) {
            let rim = ext.rim;
            let ly = y - iy0;
            let edge_row = ly < rim.top.max(rim.corner) || ly >= img.h as i32 - rim.bottom.max(rim.corner);
            let whole = ly < rim.top || ly >= img.h as i32 - rim.bottom;
            let (l_reach, r_reach) = if edge_row {
                (rim.left.max(rim.corner), rim.right.max(rim.corner))
            } else {
                (rim.left, rim.right)
            };
            let spans = if whole {
                [(a, b), (b, b)]
            } else {
                [(a, (ix0 + l_reach).min(b)), ((ix1 - r_reach).max(a), b)]
            };
            for (s0, s1) in spans {
                for x in s0..s1 {
                    if ext.covers(x, y) {
                        let c = ext.color(x, y);
                        let px = &mut row[x as usize * 4..x as usize * 4 + 3];
                        for i in 0..3 {
                            px[i] = (c[i] + 0.5) as u8;
                        }
                    }
                }
            }
        }
    }
    if !corner {
        return;
    }

    // Углы: сглаженный край по расстоянию до скруглённого прямоугольника.
    let outer = (fx0 as f32, fy0 as f32, fx1 as f32, fy1 as f32);
    let inner = (ix0 as f32, iy0 as f32, ix1 as f32, iy1 as f32);
    let inner_radii = l.radii.map(|r| (r - l.inset as f32).max(0.0));
    for x in (fx0..mx0).chain(mx1..fx1) {
        let (cx, cy) = (x as f32 + 0.5, y as f32 + 0.5);
        let cover = (0.5 - distance(cx, cy, outer, &l.radii)).clamp(0.0, 1.0);
        if cover <= 0.0 {
            continue;
        }
        let covered = ext.is_some_and(|e| e.covers(x, y));
        let inside = src_row.filter(|_| x >= ix0 && x < ix1 && !covered).map(|src| {
            let p = &src[(x - ix0) as usize * 4..];
            [p[0] as f32, p[1] as f32, p[2] as f32]
        });
        let color = match (inside, ext) {
            (Some(shot), None) => shot,
            (Some(shot), Some(ext)) => mix(
                ext.color(x, y),
                shot,
                (0.5 - distance(cx, cy, inner, &inner_radii)).clamp(0.0, 1.0),
            ),
            (None, Some(ext)) => ext.color(x, y),
            (None, None) => continue,
        };
        let px = &mut row[x as usize * 4..x as usize * 4 + 3];
        for i in 0..3 {
            px[i] = (px[i] as f32 + (color[i] - px[i] as f32) * cover + 0.5) as u8;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shot(w: u32, h: u32) -> Rendered {
        let rgba = (0..w * h).flat_map(|i| [(i % w) as u8, (i / w) as u8, 77, 255]).collect();
        Rendered { w, h, rgba }
    }

    fn pixel(img: &Rendered, x: u32, y: u32) -> [u8; 4] {
        let o = ((y * img.w + x) * 4) as usize;
        img.rgba[o..o + 4].try_into().unwrap()
    }

    #[test]
    fn centered_shot_gets_equal_padding() {
        let o = Backdrop { padding: 0.5, ..Backdrop::default() };
        let l = layout(400, 100, &o);
        // характерный размер 200, поля 0.5 × 22 % = 22 px
        assert_eq!((l.w, l.h), (444, 144));
        assert_eq!(l.frame, (22, 22, 422, 122));
        assert!(l.radii.iter().all(|r| *r > 0.0));
    }

    #[test]
    fn ratio_grows_the_short_side_only() {
        let o = Backdrop { ratio: Ratio::R16x9, padding: 0.0, ..Backdrop::default() };
        let l = layout(300, 300, &o);
        assert_eq!((l.w, l.h), (533, 300));
        // лишнее место делится пополам
        assert_eq!(l.frame, (116, 0, 416, 300));
        let tall = layout(300, 300, &Backdrop { ratio: Ratio::R9x16, ..o });
        assert_eq!((tall.w, tall.h), (300, 533));
    }

    #[test]
    fn aligned_shot_touches_the_edge_with_square_corners() {
        // правый нижний угол
        let o = Backdrop { align: 8, padding: 0.5, ratio: Ratio::R1x1, ..Backdrop::default() };
        let l = layout(400, 100, &o);
        assert_eq!((l.frame.2, l.frame.3), (l.w as i32, l.h as i32));
        assert_eq!(l.w, l.h);
        // скруглён только угол, который не лежит на границе
        assert!(l.radii[0] > 0.0);
        assert_eq!(&l.radii[1..], &[0.0, 0.0, 0.0]);
    }

    #[test]
    fn nothing_to_add_returns_the_shot_itself() {
        let src = shot(64, 40);
        let o = Backdrop { padding: 0.0, radius: 0.0, shadow: 0.0, ..Backdrop::default() };
        let out = compose(&src, &o);
        assert_eq!((out.w, out.h), (64, 40));
        assert_eq!(out.rgba, src.rgba);
    }

    #[test]
    fn shot_is_kept_and_corners_are_cut() {
        let src = shot(200, 120);
        let o = Backdrop { padding: 0.5, radius: 1.0, shadow: 1.0, ..Backdrop::default() };
        let l = layout(src.w, src.h, &o);
        let out = compose(&src, &o);
        assert_eq!((out.w, out.h), (l.w, l.h));
        let (fx, fy) = (l.frame.0 as u32, l.frame.1 as u32);
        // середина снимка перенесена без изменений
        assert_eq!(pixel(&out, fx + 100, fy + 60), pixel(&src, 100, 60));
        // в самом углу рамки — фон, а не снимок
        assert_ne!(pixel(&out, fx, fy), pixel(&src, 0, 0));
        // под снимком лежит тень: фон там темнее, чем над снимком
        let (above, below) = (pixel(&out, fx + 100, fy - 6), pixel(&out, fx + 100, fy + 126));
        assert!(below[0] < above[0] && below[2] < above[2], "{above:?} {below:?}");
    }

    /// Тёмное окно со светлой рамкой в 1 px по краю — как у окон Windows 11.
    /// Левая половина окна темнее правой.
    fn dark_window(w: u32, h: u32) -> Rendered {
        let mut src = shot(w, h);
        for (i, px) in src.rgba.chunks_exact_mut(4).enumerate() {
            let (x, y) = (i as u32 % w, i as u32 / w);
            let border = x == 0 || y == 0 || x == w - 1 || y == h - 1;
            let c = if border { 200 } else if x < w / 2 { 30 } else { 60 };
            px[..3].fill(c);
        }
        src
    }

    #[test]
    fn inset_continues_the_shot_and_skips_a_thin_border() {
        let src = dark_window(100, 80);
        let o = Backdrop { inset: 1.0, radius: 0.0, shadow: 0.0, ..Backdrop::default() };
        let l = layout(100, 80, &o);
        assert!(l.inset >= 4);
        let out = compose(&src, &o);
        let (ix0, iy0) = ((l.frame.0 + l.inset) as u32, (l.frame.1 + l.inset) as u32);
        // слева от снимка — тёмный цвет окна, а не светлая рамка
        assert_eq!(pixel(&out, ix0 - 1, iy0 + 40)[..3], [30, 30, 30]);
        // сверху цвет продолжает то, что под ним: над левой половиной темнее, над правой светлее
        assert_eq!(pixel(&out, ix0 + 10, iy0 - 1)[..3], [30, 30, 30]);
        assert_eq!(pixel(&out, ix0 + 90, iy0 - 1)[..3], [60, 60, 60]);
        // и в самом углу рамки — цвет окна, без светлого пятна
        let c = pixel(&out, l.frame.0 as u32, l.frame.1 as u32);
        assert!((28..=34).contains(&c[0]), "{c:?}");
    }

    /// Окно Windows 11: тёмное, со светлой обводкой в 1 px и скруглёнными углами радиуса `r`,
    /// за которыми виден красный рабочий стол.
    fn win11_window(w: u32, h: u32, r: f32) -> Rendered {
        let mut src = shot(w, h);
        for (i, px) in src.rgba.chunks_exact_mut(4).enumerate() {
            let (x, y) = ((i as u32 % w) as f32 + 0.5, (i as u32 / w) as f32 + 0.5);
            let qx = if x < r { r - x } else if x > w as f32 - r { x - (w as f32 - r) } else { 0.0 };
            let qy = if y < r { r - y } else if y > h as f32 - r { y - (h as f32 - r) } else { 0.0 };
            let d = if qx > 0.0 && qy > 0.0 { qx.hypot(qy) } else { 0.0 };
            let edge = x < 1.0 || y < 1.0 || x > w as f32 - 1.0 || y > h as f32 - 1.0;
            let c: [u8; 3] = if d > r {
                [220, 0, 0]
            } else if d > r - 1.0 || edge {
                [200, 200, 200]
            } else {
                [30, 30, 30]
            };
            px[..3].copy_from_slice(&c);
        }
        src
    }

    #[test]
    fn finds_the_window_rim_but_not_ordinary_edges() {
        let rim = Rim::detect(&win11_window(300, 200, 12.0));
        assert_eq!((rim.top, rim.bottom, rim.left, rim.right), (1, 1, 1, 1));
        assert!((9..=16).contains(&rim.corner), "{rim:?}");
        // градиент по краю — это содержимое, а не обводка
        assert_eq!(Rim::detect(&shot(300, 200)), Rim::default());
        // однотонный снимок без отличающейся линии по краю — тоже
        let mut flat = shot(300, 200);
        for px in flat.rgba.chunks_exact_mut(4) {
            px[..3].fill(30);
        }
        assert_eq!(Rim::detect(&flat), Rim::default());
    }

    #[test]
    fn inset_hides_the_window_rim_and_desktop_corners() {
        let src = win11_window(300, 200, 12.0);
        let o = Backdrop { inset: 1.0, radius: 0.0, shadow: 0.0, ..Backdrop::default() };
        let l = layout(300, 200, &o);
        let out = compose(&src, &o);
        let (ix0, iy0) = ((l.frame.0 + l.inset) as u32, (l.frame.1 + l.inset) as u32);
        // обводка и рабочий стол в углах закрыты цветом окна, середина окна не тронута
        for (x, y) in [(0, 100), (150, 0), (299, 100), (150, 199), (0, 0), (2, 2), (297, 197), (4, 1)] {
            let c = pixel(&out, ix0 + x, iy0 + y);
            assert!(c[0] < 45 && c[1] < 45, "({x}, {y}) {c:?}");
        }
        assert_eq!(pixel(&out, ix0 + 150, iy0 + 100), pixel(&src, 150, 100));
        assert_eq!(pixel(&out, ix0 + 14, iy0 + 14), pixel(&src, 14, 14));
        // без отступа снимок остаётся как был, вместе с обводкой
        let plain = Backdrop { inset: 0.0, ..o };
        let l = layout(300, 200, &plain);
        let out = compose(&src, &plain);
        assert_eq!(pixel(&out, l.frame.0 as u32, l.frame.1 as u32 + 100), [200, 200, 200, 255]);
    }

    #[test]
    fn inset_spreads_details_far_from_the_edge() {
        // одна яркая точка на краю: рядом с краем она видна, у внешней границы рамки — расплылась
        let mut src = shot(200, 200);
        for px in src.rgba.chunks_exact_mut(4) {
            px[..3].fill(20);
        }
        for y in 0..10 {
            for x in 98..102 {
                let o = ((y * 200 + x) * 4) as usize;
                src.rgba[o..o + 3].fill(250);
            }
        }
        let o = Backdrop { inset: 1.0, radius: 0.0, shadow: 0.0, ..Backdrop::default() };
        let l = layout(200, 200, &o);
        let out = compose(&src, &o);
        let (ix0, iy0) = ((l.frame.0 + l.inset) as u32, (l.frame.1 + l.inset) as u32);
        let near = pixel(&out, ix0 + 100, iy0 - 1)[0];
        let far = pixel(&out, ix0 + 100, l.frame.1 as u32)[0];
        assert_eq!(near, 250);
        assert!(far < 80, "{far}");
    }

    /// Пример рамки на тёмном окне — посмотреть глазами: `cargo test inset_example -- --ignored`.
    #[test]
    #[ignore]
    fn inset_example() {
        let (w, h) = (640u32, 400u32);
        let mut src = win11_window(w, h, 12.0);
        for (i, px) in src.rgba.chunks_exact_mut(4).enumerate() {
            let (x, y) = (i as u32 % w, i as u32 / w);
            if px[0] != 30 {
                continue; // обводка и углы окна
            }
            let c: [u8; 3] = if y < 40 {
                [32, 32, 36]
            } else if (90..120).contains(&y) && (170..520).contains(&x) {
                [80, 140, 255]
            } else if x < 150 {
                [40, 40, 46]
            } else {
                [24, 24, 28]
            };
            px[..3].copy_from_slice(&c);
        }
        let o = Backdrop { background: 8, inset: 1.0, padding: 0.5, ..Backdrop::default() };
        let out = compose(&src, &o);
        let img = image::RgbaImage::from_raw(out.w, out.h, out.rgba).unwrap();
        let dir = std::env::var("GLINT_SHEET").unwrap_or_else(|_| "target".into());
        img.save(std::path::Path::new(&dir).join("inset.png")).unwrap();
    }

    /// Все фоны на одном листе — посмотреть глазами: `cargo test sheet -- --ignored`.
    #[test]
    #[ignore]
    fn sheet() {
        let src = shot(300, 180);
        let cols = 5u32;
        let gap = 10u32;
        let cards: Vec<Rendered> = (0..PRESETS.len())
            .map(|i| compose(&src, &Backdrop { background: i, padding: 0.5, ..Backdrop::default() }))
            .collect();
        let (w, h) = (cards[0].w, cards[0].h);
        let rows = (cards.len() as u32).div_ceil(cols);
        let mut out = image::RgbaImage::from_pixel(
            cols * (w + gap) + gap,
            rows * (h + gap) + gap,
            image::Rgba([24, 24, 24, 255]),
        );
        for (i, card) in cards.iter().enumerate() {
            let (ox, oy) = (gap + (i as u32 % cols) * (w + gap), gap + (i as u32 / cols) * (h + gap));
            for y in 0..h {
                for x in 0..w {
                    out.put_pixel(ox + x, oy + y, image::Rgba(pixel(card, x, y)));
                }
            }
        }
        let dir = std::env::var("GLINT_SHEET").unwrap_or_else(|_| "target".into());
        out.save(std::path::Path::new(&dir).join("backdrops.png")).unwrap();
    }
}
