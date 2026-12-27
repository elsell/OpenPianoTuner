//! Gradient-boosted trees: the learned strike check, trained on 12,000 mixes of piano and noise, and the check for other
//! sounds over a ringing string ([`crate::others`]).

use crate::bytes::Bytes;

/// Measurements the trees look at, per candidate key.
pub const FEATURE_COUNT: usize = 38;

const LEAF: u8 = u8::MAX;

#[derive(Clone, Copy, Debug)]
struct Node {
    /// Threshold of a split, or the value of a leaf.
    value: f64,
    /// Measurement compared, or [`LEAF`].
    feature: u8,
    missing_goes_left: bool,
    /// Right child within the tree; the left child is the next node.
    right: u8,
}

/// The trees, ready to use.
#[derive(Clone, Debug)]
pub(crate) struct Trees {
    base: f64,
    nodes: Vec<Node>,
    /// Where each tree starts in `nodes`.
    roots: Vec<u32>,
}

impl Trees {
    /// The strike check that ships with the crate.
    pub fn for_strikes() -> Trees {
        Trees::read(include_bytes!("../models/strike_trees.bin"))
    }

    /// The check for other sounds that ships with the crate.
    pub fn for_other_sounds() -> Trees {
        Trees::read(include_bytes!("../models/other_sounds.bin"))
    }

    fn read(file: &[u8]) -> Trees {
        let mut bytes = Bytes(file);
        assert_eq!(bytes.take(4), b"OTT1");
        let base = bytes.f64();
        let mut nodes = Vec::new();
        let roots = (0..bytes.u16())
            .map(|_| {
                let root = nodes.len() as u32;
                for _ in 0..bytes.u8() {
                    let packed = bytes.u32();
                    let mantissa = (packed & 0x1f_ffff) as i32 - (1 << 20);
                    let value = f64::from(mantissa) / 10f64.powi((packed >> 21 & 7) as i32);
                    let feature = (packed >> 24 & 63) as u8;
                    let missing_goes_left = packed >> 30 & 1 == 1;
                    nodes.push(if feature == 63 {
                        Node {
                            value,
                            feature: LEAF,
                            missing_goes_left,
                            right: 0,
                        }
                    } else {
                        Node {
                            value,
                            feature,
                            missing_goes_left,
                            right: bytes.u8() as u8,
                        }
                    });
                }
                root
            })
            .collect();
        Trees { base, nodes, roots }
    }

    /// How likely these measurements are what the trees look for.
    pub fn probability(&self, features: &[f64]) -> f64 {
        1.0 / (1.0 + (-self.log_odds(features)).exp())
    }

    pub fn log_odds(&self, features: &[f64]) -> f64 {
        self.roots.iter().fold(self.base, |sum, &root| {
            let tree = &self.nodes[root as usize..];
            let mut i = 0;
            loop {
                let node = tree[i];
                if node.feature == LEAF {
                    return sum + node.value;
                }
                let v = features[usize::from(node.feature)];
                let left = if v.is_nan() {
                    node.missing_goes_left
                } else {
                    v <= node.value
                };
                i = if left { i + 1 } else { usize::from(node.right) };
            }
        })
    }
}
