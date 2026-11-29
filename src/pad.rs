use serde::{Deserialize, Serialize};
use vigem_client::{XButtons, XGamepad};

pub const INPUTS: [&str; 15] = [
    "Vuông",
    "Chéo",
    "Tròn",
    "Tam giác",
    "L1",
    "R1",
    "Share",
    "Options",
    "L3",
    "R3",
    "PS",
    "Lên",
    "Phải",
    "Xuống",
    "Trái",
];
pub const OUTPUTS: [&str; 16] = [
    "X", "A", "B", "Y", "LB", "RB", "Back", "Start", "LS", "RS", "Guide", "Lên", "Phải", "Xuống",
    "Trái", "Tắt",
];
const MASK: [u16; 16] = [
    0x4000, 0x1000, 0x2000, 0x8000, 0x100, 0x200, 0x20, 0x10, 0x40, 0x80, 0x400, 1, 8, 2, 4, 0,
];

#[derive(Clone, Serialize, Deserialize)]
pub struct Profile {
    pub name: String,
    pub map: [usize; 15],
    pub dead: u8,
}
impl Default for Profile {
    fn default() -> Self {
        Self {
            name: "Mặc định".into(),
            map: std::array::from_fn(|i| i),
            dead: 6,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pad {
    pub sticks: [u8; 4],
    pub triggers: [u8; 2],
    pub down: [bool; 15],
    pub extra_buttons: [bool; 3],
}
impl Default for Pad {
    fn default() -> Self {
        Self {
            sticks: [128; 4],
            triggers: [0; 2],
            down: [false; 15],
            extra_buttons: [false; 3],
        }
    }
}
pub fn decode(bytes: &[u8]) -> Option<Pad> {
    let offset = match bytes.first()? {
        1 => 1,
        0x11 => 3,
        _ => return None,
    };
    let data = bytes.get(offset..offset + 9)?;
    let mut p = Pad::default();
    p.sticks.copy_from_slice(&data[..4]);
    p.triggers.copy_from_slice(&data[7..9]);
    for i in 0..4 {
        p.down[i] = data[4] & (16 << i) != 0;
    }
    for (i, bit) in [0, 1, 4, 5, 6, 7].into_iter().enumerate() {
        p.down[i + 4] = data[5] & (1 << bit) != 0;
    }
    p.extra_buttons = [data[5] & 4 != 0, data[5] & 8 != 0, data[6] & 2 != 0];
    p.down[10] = data[6] & 1 != 0;
    let d = data[4] & 15;
    p.down[11..].copy_from_slice(&[
        matches!(d, 0 | 1 | 7),
        matches!(d, 1..=3),
        matches!(d, 3..=5),
        matches!(d, 5..=7),
    ]);
    Some(p)
}
fn axis(v: u8, dead: u8) -> i16 {
    let n = (v as f32 - 127.5) / 127.5;
    let zone = dead.min(40) as f32 / 100.;
    (n.signum() * ((n.abs() - zone).max(0.) / (1. - zone)) * 32767.).round() as i16
}
impl Pad {
    pub fn xbox(&self, p: &Profile) -> XGamepad {
        let mut mask = 0;
        for (i, &on) in self.down.iter().enumerate() {
            if on {
                mask |= MASK[p.map[i].min(15)]
            }
        }
        let [x, y, rx, ry] = self.sticks.map(|v| axis(v, p.dead));
        XGamepad {
            buttons: XButtons(mask),
            left_trigger: self.triggers[0],
            right_trigger: self.triggers[1],
            thumb_lx: x,
            thumb_ly: -y,
            thumb_rx: rx,
            thumb_ry: -ry,
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn usb_and_bluetooth() {
        let data = [128, 127, 0, 255, 0x21, 0x21, 0, 55, 99];
        for prefix in [vec![1], vec![17, 0, 0]] {
            let mut b = prefix;
            b.extend(data);
            let pad = decode(&b).unwrap();
            let x = pad.xbox(&Profile::default());
            assert_eq!(x.buttons.raw, 0x1000 | 1 | 8 | 0x100 | 0x10);
            assert_eq!(
                (x.thumb_lx, x.thumb_ly, x.thumb_rx, x.thumb_ry),
                (0, 0, -32767, -32767)
            );
            assert_eq!((x.left_trigger, x.right_trigger), (55, 99));
        }
    }
    #[test]
    fn remap_and_release() {
        let mut p = Profile::default();
        p.map[1] = 3;
        let mut input = Pad::default();
        input.down[1] = true;
        assert_eq!(input.xbox(&p).buttons.raw, 0x8000);
        input.down[1] = false;
        assert_eq!(input.xbox(&p).buttons.raw, 0);
    }
    #[test]
    fn rejects_invalid() {
        assert!(decode(&[17, 0, 0, 4]).is_none());
        assert!(decode(&[5; 64]).is_none());
    }
}
