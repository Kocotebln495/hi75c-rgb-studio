use serde::{Deserialize, Serialize};

pub const KEY_COUNT: usize = 90;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const BLACK: Self = Self { r: 0, g: 0, b: 0 };
    pub fn lerp(self, other: Self, t: f32) -> Self {
        let c = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t.clamp(0.0, 1.0)).round() as u8;
        Self {
            r: c(self.r, other.r),
            g: c(self.g, other.g),
            b: c(self.b, other.b),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Frame {
    pub name: String,
    pub duration_ms: u32,
    pub colors: Vec<Rgb>,
}

impl Frame {
    pub fn blank(index: usize) -> Self {
        Self {
            name: format!("Frame {}", index + 1),
            duration_ms: 120,
            colors: vec![Rgb::BLACK; KEY_COUNT],
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Project {
    pub format_version: u32,
    pub loop_animation: bool,
    pub frames: Vec<Frame>,
}

impl Default for Project {
    fn default() -> Self {
        Self {
            format_version: 1,
            loop_animation: true,
            frames: vec![Frame::blank(0)],
        }
    }
}

// LED indices follow the installed LEOBOG "Hi75 RGB Keyboard" profile
// (VID:PID 258A:010C); the UI positions are independent of device transport.
#[derive(Clone, Copy)]
pub struct Key {
    pub label: &'static str,
    pub led: usize,
    pub x: f32,
    pub y: f32,
    pub w: f32,
}

pub fn hi75_layout() -> Vec<Key> {
    let mut out = Vec::new();
    fn row(
        out: &mut Vec<Key>,
        y: f32,
        start: f32,
        labels: &[&'static str],
        widths: &[f32],
        leds: &[usize],
    ) {
        debug_assert_eq!(labels.len(), widths.len());
        debug_assert_eq!(labels.len(), leds.len());
        let mut x = start;
        for ((label, w), led) in labels.iter().zip(widths).zip(leds) {
            out.push(Key {
                label,
                led: *led,
                x,
                y,
                w: *w,
            });
            x += *w + 0.12;
        }
    }
    row(
        &mut out,
        0.0,
        0.0,
        &[
            "Esc", "F1", "F2", "F3", "F4", "F5", "F6", "F7", "F8", "F9", "F10", "F11", "F12",
        ],
        &[
            1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0,
        ],
        &[0, 12, 18, 24, 30, 36, 42, 48, 54, 60, 66, 72, 78],
    );
    row(
        &mut out,
        1.18,
        0.0,
        &[
            "~", "1", "2", "3", "4", "5", "6", "7", "8", "9", "0", "-", "=", "Back", "Del",
        ],
        &[
            1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 2.0, 1.0,
        ],
        &[1, 7, 13, 19, 25, 31, 37, 43, 49, 55, 61, 67, 73, 79, 85],
    );
    row(
        &mut out,
        2.36,
        0.0,
        &[
            "Tab", "Q", "W", "E", "R", "T", "Y", "U", "I", "O", "P", "[", "]", "\\", "End",
        ],
        &[
            1.5, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0,
        ],
        &[2, 8, 14, 20, 26, 32, 38, 44, 50, 56, 62, 68, 74, 80, 86],
    );
    row(
        &mut out,
        3.54,
        0.0,
        &[
            "Caps", "A", "S", "D", "F", "G", "H", "J", "K", "L", ";", "'", "Enter", "PgUp",
        ],
        &[
            1.75, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 2.25, 1.0,
        ],
        &[3, 9, 15, 21, 27, 33, 39, 45, 51, 57, 63, 69, 81, 87],
    );
    row(
        &mut out,
        4.72,
        0.0,
        &[
            "Shift", "Z", "X", "C", "V", "B", "N", "M", ",", ".", "/", "Shift", "↑", "PgDn",
        ],
        &[
            2.25, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.75, 1.0, 1.0,
        ],
        &[4, 10, 16, 22, 28, 34, 40, 46, 52, 58, 64, 70, 82, 88],
    );
    row(
        &mut out,
        5.90,
        0.0,
        &[
            "LCtrl", "LWin", "LAlt", "Space", "RAlt", "Fn", "RCtrl", "←", "↓", "→",
        ],
        &[1.25, 1.25, 1.25, 6.25, 1.0, 1.0, 1.25, 1.0, 1.0, 1.0],
        &[5, 11, 17, 35, 53, 59, 65, 77, 83, 89],
    );
    out.push(Key {
        label: "Núm",
        led: 84,
        x: 15.2,
        y: 0.0,
        w: 1.0,
    });
    out
}

pub fn interpolate(a: &Frame, b: &Frame, steps: usize) -> Vec<Frame> {
    if steps == 0 {
        return vec![];
    }
    (1..=steps)
        .map(|s| {
            let t = s as f32 / (steps + 1) as f32;
            let colors = (0..KEY_COUNT)
                .map(|i| {
                    a.colors
                        .get(i)
                        .copied()
                        .unwrap_or_default()
                        .lerp(b.colors.get(i).copied().unwrap_or_default(), t)
                })
                .collect();
            Frame {
                name: format!("Nội suy {s}"),
                duration_ms: a.duration_ms,
                colors,
            }
        })
        .collect()
}

pub fn effect_colors(kind: usize, keys: &[Key], color: Rgb) -> Vec<Rgb> {
    let mut colors = vec![Rgb::BLACK; KEY_COUNT];
    let n = keys.len().max(1) as f32;
    for (i, key) in keys.iter().enumerate() {
        let t = i as f32 / n;
        colors[key.led] = match kind {
            0 => color,
            1 => hsv(t * 6.0, 1.0, 1.0),
            2 => {
                let wave = (0.5 + 0.5 * (t * std::f32::consts::TAU).sin()).clamp(0.0, 1.0);
                Rgb {
                    r: (color.r as f32 * wave) as u8,
                    g: (color.g as f32 * wave) as u8,
                    b: (color.b as f32 * wave) as u8,
                }
            }
            _ => hsv((t * 0.8) * 6.0, 0.9, 1.0),
        };
    }
    colors
}

fn hsv(h: f32, s: f32, v: f32) -> Rgb {
    let c = v * s;
    let x = c * (1.0 - ((h % 2.0) - 1.0).abs());
    let m = v - c;
    let (r, g, b) = match h as i32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    Rgb {
        r: ((r + m) * 255.0) as u8,
        g: ((g + m) * 255.0) as u8,
        b: ((b + m) * 255.0) as u8,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn layout_has_unique_led_indices_in_range() {
        let keys = hi75_layout();
        assert_eq!(keys.len(), 82); // 81 keys plus the wheel
        let mut indices: Vec<_> = keys.iter().map(|k| k.led).collect();
        indices.sort_unstable();
        indices.dedup();
        assert_eq!(indices.len(), keys.len());
        assert!(indices.iter().all(|i| *i < KEY_COUNT));
    }
    #[test]
    fn interpolation_produces_middle_colors() {
        let mut a = Frame::blank(0);
        let mut b = Frame::blank(1);
        a.colors[0] = Rgb {
            r: 0,
            g: 20,
            b: 100,
        };
        b.colors[0] = Rgb {
            r: 200,
            g: 220,
            b: 0,
        };
        let mid = interpolate(&a, &b, 1);
        assert_eq!(mid.len(), 1);
        assert_eq!(
            mid[0].colors[0],
            Rgb {
                r: 100,
                g: 120,
                b: 50
            }
        );
    }
}
