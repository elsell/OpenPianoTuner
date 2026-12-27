//! Signing in: the code flow with PKCE, which needs no password in the app and no secret in its source. The server says which sign-in
//! provider it trusts, and the person signs in on that one's own page. What comes back is a code, worth something only together with
//! the proof kept here. The provider gives the tokens for it, and decides how long a device stays signed in.

use crate::export::base64;
use serde::{Deserialize, Serialize};

/// What the app is called at the provider, and what it asks to use there: the pianos on the server, and nothing about the person.
const CLIENT: &str = "open-piano-tuner";
const SCOPE: &str = "pianos";

/// Where to sign in, as every OpenID Connect provider says it.
#[derive(Deserialize)]
pub struct Provider {
    authorization_endpoint: String,
    token_endpoint: String,
}

/// Things nobody can guess, from 32 bytes of the device's own source of chance.
pub struct Chance {
    seed: [u8; 32],
    made: u64,
}
impl Chance {
    pub fn new(seed: [u8; 32]) -> Chance {
        Chance { seed, made: 0 }
    }
    fn bytes(&mut self) -> [u8; 32] {
        self.made += 1;
        sha256(&[&self.seed[..], &self.made.to_be_bytes()].concat())
    }
    pub fn number(&mut self) -> u64 {
        u64::from_be_bytes(*self.bytes().first_chunk().expect("32 bytes"))
    }
    /// 32 letters and digits.
    pub fn word(&mut self) -> String {
        self.bytes()[..16].iter().map(|b| format!("{b:02x}")).collect()
    }
}

/// What only this device may know. The app keeps it where the device keeps passwords.
#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Secret {
    /// Where the provider gives out tokens.
    pub tokens: String,
    /// Gets new tokens for as long as this device is signed in. It works once: each new token brings the next one.
    pub refresh: String,
    /// While the sign-in page is open: what proves that the code is ours, and what has to come back with it.
    pub proof: String,
    pub state: String,
    /// What versions before 2027 were signed in with. No server takes it any more.
    #[serde(skip_serializing)]
    pub pass: String,
}
impl Secret {
    /// None for a provider whose addresses anyone on the way could read.
    pub fn new(chance: &mut Chance, provider: &Provider) -> Option<Secret> {
        let safe = |url: &String| server(url).is_some_and(|s| url.starts_with(&s));
        (safe(&provider.authorization_endpoint) && safe(&provider.token_endpoint)).then(|| Secret {
            tokens: provider.token_endpoint.clone(),
            refresh: String::new(),
            proof: chance.word() + &chance.word(),
            state: chance.word(),
            pass: String::new(),
        })
    }
    pub fn page(&self, provider: &Provider, back: &str) -> String {
        let page = &provider.authorization_endpoint;
        let and = if page.contains('?') { '&' } else { '?' };
        let challenge = base64(&sha256(self.proof.as_bytes())).replace('+', "-").replace('/', "_").replace('=', "");
        format!(
            "{page}{and}client_id={CLIENT}&redirect_uri={}&response_type=code&scope={SCOPE}&state={}&code_challenge={challenge}&code_challenge_method=S256",
            escape(back),
            self.state
        )
    }
    /// The code in the address the sign-in page came back to, when it answers what was asked here.
    pub fn code(&self, address: &str) -> Option<String> {
        let query = address.split_once('?')?.1.split('#').next()?;
        let get = |name: &str| query.split('&').filter_map(|p| p.split_once('=')).find(|p| p.0 == name).map(|p| p.1);
        // the code goes out again just as escaped as it came in
        get("code").filter(|_| !self.state.is_empty() && get("state") == Some(&self.state)).map(str::to_owned)
    }
    /// What the provider takes in exchange for the first token, and for each one after it.
    pub fn first(&self, code: &str, back: &str) -> String {
        format!("grant_type=authorization_code&client_id={CLIENT}&code={code}&redirect_uri={}&code_verifier={}", escape(back), self.proof)
    }
    pub fn next(&self) -> String {
        format!("grant_type=refresh_token&client_id={CLIENT}&refresh_token={}", escape(&self.refresh))
    }
}

/// `https://tuning.example.com` from what someone typed. Without https only on this computer or the local network. None for words
/// that can't be an address.
pub fn server(typed: &str) -> Option<String> {
    let typed = typed.trim().to_lowercase();
    let (scheme, rest) = typed.split_once("://").unwrap_or(("", &typed));
    let host = rest.split('/').next().filter(|h| !h.is_empty() && h.chars().all(|c| c.is_alphanumeric() || ".-:[]".contains(c)))?;
    let name = host.split(':').next()?;
    let near = name == "localhost" || name.ends_with(".local") || name.parse::<std::net::Ipv4Addr>().is_ok_and(|a| a.is_loopback() || a.is_private());
    Some(format!("{}://{host}", if near && scheme != "https" { "http" } else { "https" }))
}

pub fn escape(text: &str) -> String {
    text.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-._~".contains(&b) { char::from(b).to_string() } else { format!("%{b:02X}") }).collect()
}

/// SHA-256, as FIPS 180-4 writes it down.
pub fn sha256(message: &[u8]) -> [u8; 32] {
    #[rustfmt::skip]
    const K: [u32; 64] = [
        0x428a_2f98, 0x7137_4491, 0xb5c0_fbcf, 0xe9b5_dba5, 0x3956_c25b, 0x59f1_11f1, 0x923f_82a4, 0xab1c_5ed5,
        0xd807_aa98, 0x1283_5b01, 0x2431_85be, 0x550c_7dc3, 0x72be_5d74, 0x80de_b1fe, 0x9bdc_06a7, 0xc19b_f174,
        0xe49b_69c1, 0xefbe_4786, 0x0fc1_9dc6, 0x240c_a1cc, 0x2de9_2c6f, 0x4a74_84aa, 0x5cb0_a9dc, 0x76f9_88da,
        0x983e_5152, 0xa831_c66d, 0xb003_27c8, 0xbf59_7fc7, 0xc6e0_0bf3, 0xd5a7_9147, 0x06ca_6351, 0x1429_2967,
        0x27b7_0a85, 0x2e1b_2138, 0x4d2c_6dfc, 0x5338_0d13, 0x650a_7354, 0x766a_0abb, 0x81c2_c92e, 0x9272_2c85,
        0xa2bf_e8a1, 0xa81a_664b, 0xc24b_8b70, 0xc76c_51a3, 0xd192_e819, 0xd699_0624, 0xf40e_3585, 0x106a_a070,
        0x19a4_c116, 0x1e37_6c08, 0x2748_774c, 0x34b0_bcb5, 0x391c_0cb3, 0x4ed8_aa4a, 0x5b9c_ca4f, 0x682e_6ff3,
        0x748f_82ee, 0x78a5_636f, 0x84c8_7814, 0x8cc7_0208, 0x90be_fffa, 0xa450_6ceb, 0xbef9_a3f7, 0xc671_78f2,
    ];
    #[rustfmt::skip]
    let mut h: [u32; 8] = [
        0x6a09_e667, 0xbb67_ae85, 0x3c6e_f372, 0xa54f_f53a, 0x510e_527f, 0x9b05_688c, 0x1f83_d9ab, 0x5be0_cd19,
    ];
    let mut data = message.to_vec();
    data.push(0x80);
    data.resize((message.len() + 9).next_multiple_of(64), 0);
    let end = data.len() - 8;
    data[end..].copy_from_slice(&(8 * message.len() as u64).to_be_bytes());
    for block in data.as_chunks::<64>().0 {
        let mut w = [0u32; 64];
        for (w, b) in w.iter_mut().zip(block.as_chunks::<4>().0) {
            *w = u32::from_be_bytes(*b);
        }
        for i in 16..64 {
            let (a, b) = (w[i - 15], w[i - 2]);
            let s0 = a.rotate_right(7) ^ a.rotate_right(18) ^ (a >> 3);
            let s1 = b.rotate_right(17) ^ b.rotate_right(19) ^ (b >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let mut v = h;
        for i in 0..64 {
            let [a, b, c, d, e, f, g, last] = v;
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let t1 = last.wrapping_add(s1).wrapping_add((e & f) ^ (!e & g)).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let t2 = s0.wrapping_add((a & b) ^ (a & c) ^ (b & c));
            v = [t1.wrapping_add(t2), a, b, c, d.wrapping_add(t1), e, f, g];
        }
        for (h, v) in h.iter_mut().zip(v) {
            *h = h.wrapping_add(v);
        }
    }
    let mut out = [0; 32];
    out.as_chunks_mut::<4>().0.iter_mut().zip(h).for_each(|(o, h)| *o = h.to_be_bytes());
    out
}
