//! The learned strike check: gradient-boosted trees trained on 12,000 mixes of piano and noise.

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
pub(crate) struct StrikeTrees {
    base: f64,
    nodes: Vec<Node>,
    /// Where each tree starts in `nodes`.
    roots: Vec<u32>,
}

impl StrikeTrees {
    /// Unpacks the model that ships with the crate.
    pub fn embedded() -> StrikeTrees {
        let mut bytes = Bytes(include_bytes!("../models/strike_trees.bin"));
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
        StrikeTrees { base, nodes, roots }
    }

    /// How likely these measurements are a piano strike on the key they were taken for.
    pub fn probability(&self, features: &[f64; FEATURE_COUNT]) -> f64 {
        let sum = self.roots.iter().fold(self.base, |sum, &root| {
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
        });
        1.0 / (1.0 + (-sum).exp())
    }
}
