//! Public client-side update checker & Cloudflare multi-threaded Range updater
//! for the Liunian App update service. No admin token is ever embedded.

#[cfg(any(target_os = "windows", test))]
pub const BASE_URL: &str = "https://app.liunianai.cn";
#[cfg(all(any(target_os = "windows", test), not(pro_edition)))]
pub const APP_PACKAGE: &str = "cn.liunianai.wulilife.nanhu";
#[cfg(all(any(target_os = "windows", test), pro_edition))]
pub const APP_PACKAGE: &str = "cn.liunianai.wulilife.nanhu.pro";
#[cfg(all(any(target_os = "windows", test), not(pro_edition)))]
pub const EDITION_ID: &str = "standard";
#[cfg(all(any(target_os = "windows", test), pro_edition))]
pub const EDITION_ID: &str = "pro";
#[cfg(all(any(target_os = "windows", test), not(pro_edition)))]
pub const EDITION_EXE: &str = "nanhu.exe";
#[cfg(all(any(target_os = "windows", test), pro_edition))]
pub const EDITION_EXE: &str = "nanhu-pro.exe";
#[cfg(all(any(target_os = "windows", test), not(pro_edition)))]
pub const FORBIDDEN_OTHER_EXE: &str = "nanhu-pro.exe";
#[cfg(all(any(target_os = "windows", test), pro_edition))]
pub const FORBIDDEN_OTHER_EXE: &str = "nanhu.exe";
#[cfg(all(any(target_os = "windows", test), not(pro_edition)))]
pub const UPDATES_SUBDIR: &str = "Nanhu";
#[cfg(all(any(target_os = "windows", test), pro_edition))]
pub const UPDATES_SUBDIR: &str = "NanhuPro";
#[cfg(all(any(target_os = "windows", test), not(pro_edition)))]
pub const ZIP_PREFIX: &str = "wuli-life-nanhu-v";
#[cfg(all(any(target_os = "windows", test), pro_edition))]
pub const ZIP_PREFIX: &str = "wuli-life-nanhu-pro-v";
#[cfg(all(any(target_os = "windows", test), not(pro_edition)))]
pub const EDITION_LABEL: &str = "武理人生-南湖";
#[cfg(all(any(target_os = "windows", test), pro_edition))]
pub const EDITION_LABEL: &str = "武理人生-南湖 Pro";
#[cfg(any(target_os = "windows", test))]
pub const APP_CHANNEL: &str = "stable";
const BASE_RELEASE: (u32, &str) = (1531, env!("CARGO_PKG_VERSION"));
#[cfg(not(pro_edition))]
const RELEASE: (u32, &str) = BASE_RELEASE;
#[cfg(pro_edition)]
const RELEASE: (u32, &str) = if crate::pro_hook::PRO_PATCH.0 > BASE_RELEASE.0 {
    crate::pro_hook::PRO_PATCH
} else {
    BASE_RELEASE
};
pub const APP_VERSION_NAME: &str = RELEASE.1;
#[cfg(any(target_os = "windows", test))]
pub const APP_VERSION_CODE: u32 = RELEASE.0;
pub const DOWNLOAD_PAGE_URL: &str = "https://app.liunianai.cn/apps/wuli-life-nanhu";
#[cfg(any(target_os = "windows", test))]
pub const CF_THREADS: usize = 8;
#[cfg(any(target_os = "windows", test))]
const MIN_RANGE_BYTES: u64 = 512 * 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Announcement {
    pub id: String,
    pub title: String,
    pub body: String,
    pub priority: i32,
    pub action_url: Option<String>,
    pub icon: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UpdateInfo {
    pub forced: bool,
    pub version_code: u32,
    pub version_name: String,
    pub download_url: String,
    pub file_size: u64,
    pub sha256: String,
    pub changelog: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(not(any(target_os = "windows", test)), allow(dead_code))]
pub struct BootstrapPayload {
    pub state: UpdateState,
    pub announcements: Vec<Announcement>,
    pub maintenance_message: String,
    pub changelog: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum UpdateState {
    #[default]
    Idle,
    Checking,
    UpToDate {
        latest: String,
    },
    Available(UpdateInfo),
    Maintenance,
    Offline,
}

#[derive(Clone, Debug, PartialEq, Default)]
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
pub enum DownloadState {
    #[default]
    Idle,
    Downloading {
        downloaded: u64,
        total: u64,
        speed_bps: f64,
        threads: usize,
        cf_accel: bool,
    },
    Verifying,
    ReadyToInstall {
        zip_path: String,
    },
    Failed(String),
}

pub fn safe_url(raw: &str) -> String {
    let cleaned = raw.trim().replace("\\/", "/");
    if cleaned.starts_with("https://") && !cleaned.chars().any(char::is_control) {
        cleaned
    } else {
        DOWNLOAD_PAGE_URL.to_owned()
    }
}

#[cfg(any(target_os = "windows", test))]
pub(crate) fn split_ranges(total: u64, max_threads: usize) -> Vec<(u64, u64)> {
    if total == 0 {
        return Vec::new();
    }
    let threads = if total < MIN_RANGE_BYTES || max_threads <= 1 {
        1
    } else {
        max_threads.min((total / MIN_RANGE_BYTES.max(1)).max(1) as usize)
    };
    let mut out = Vec::with_capacity(threads);
    let chunk = total / threads as u64;
    let rem = total % threads as u64;
    let mut start = 0u64;
    for i in 0..threads {
        let len = chunk + u64::from((i as u64) < rem);
        if len == 0 {
            continue;
        }
        let end = start + len - 1;
        out.push((start, end));
        start = end + 1;
    }
    out
}

#[cfg(any(target_os = "windows", test))]
pub(crate) fn parse_content_range_total(header: &str) -> Option<u64> {
    let (_, rest) = header.trim().split_once('/')?;
    let total = rest.trim();
    if total == "*" || total.is_empty() {
        return None;
    }
    total.parse().ok()
}

// Pure-Rust FIPS 180-4 SHA-256 (zero external crate dependencies).
#[cfg(any(target_os = "windows", test))]
struct Sha256 {
    state: [u32; 8],
    len: u64,
    buf: [u8; 64],
    buf_len: usize,
}

#[cfg(any(target_os = "windows", test))]
impl Sha256 {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];

    fn new() -> Self {
        Self {
            state: [
                0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
                0x5be0cd19,
            ],
            len: 0,
            buf: [0; 64],
            buf_len: 0,
        }
    }

    fn compress(state: &mut [u32; 8], block: &[u8; 64]) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                block[i * 4],
                block[i * 4 + 1],
                block[i * 4 + 2],
                block[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = *state;
        for (&wi, &ki) in w.iter().zip(&Self::K) {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = h
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(ki)
                .wrapping_add(wi);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (dst, add) in state.iter_mut().zip([a, b, c, d, e, f, g, h]) {
            *dst = dst.wrapping_add(add);
        }
    }

    fn update(&mut self, mut data: &[u8]) {
        self.len += data.len() as u64;
        if self.buf_len > 0 {
            let take = (64 - self.buf_len).min(data.len());
            self.buf[self.buf_len..self.buf_len + take].copy_from_slice(&data[..take]);
            self.buf_len += take;
            data = &data[take..];
            if self.buf_len == 64 {
                Self::compress(&mut self.state, &self.buf);
                self.buf_len = 0;
            }
        }
        while data.len() >= 64 {
            let block: &[u8; 64] = data[..64].try_into().unwrap();
            Self::compress(&mut self.state, block);
            data = &data[64..];
        }
        if !data.is_empty() {
            self.buf[..data.len()].copy_from_slice(data);
            self.buf_len = data.len();
        }
    }

    fn finish_hex(mut self) -> String {
        let bits = self.len * 8;
        self.buf[self.buf_len] = 0x80;
        self.buf_len += 1;
        if self.buf_len > 56 {
            self.buf[self.buf_len..64].fill(0);
            Self::compress(&mut self.state, &self.buf);
            self.buf_len = 0;
        }
        self.buf[self.buf_len..56].fill(0);
        self.buf[56..64].copy_from_slice(&bits.to_be_bytes());
        Self::compress(&mut self.state, &self.buf);
        let mut out = String::with_capacity(64);
        for word in self.state {
            for b in word.to_be_bytes() {
                const HEX: &[u8; 16] = b"0123456789abcdef";
                out.push(HEX[(b >> 4) as usize] as char);
                out.push(HEX[(b & 0xf) as usize] as char);
            }
        }
        out
    }
}

#[cfg(test)]
pub(crate) fn sha256_bytes(data: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(data);
    h.finish_hex()
}

#[cfg(any(target_os = "windows", test))]
pub(crate) fn sha256_file(path: &std::path::Path) -> std::io::Result<String> {
    use std::io::Read;
    let mut file = std::fs::File::open(path)?;
    let mut h = Sha256::new();
    let mut buf = [0u8; 32 * 1024];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(h.finish_hex())
}

#[cfg(any(target_os = "windows", test))]
fn find_key_value<'a>(obj: &'a str, key: &str) -> Option<&'a str> {
    let needle = format!("\"{key}\"");
    let bytes = obj.as_bytes();
    let mut depth = 0i32;
    let mut in_str = false;
    let mut escaped = false;
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if in_str {
            if escaped {
                escaped = false;
            } else if b == b'\\' {
                escaped = true;
            } else if b == b'"' {
                in_str = false;
            }
            i += 1;
            continue;
        }
        match b {
            b'{' | b'[' => depth += 1,
            b'}' | b']' => depth -= 1,
            b'"' if depth == 1 && obj[i..].starts_with(&needle) => {
                let mut j = i + needle.len();
                while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                    j += 1;
                }
                if j < bytes.len() && bytes[j] == b':' {
                    j += 1;
                    while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                        j += 1;
                    }
                    return Some(&obj[j..]);
                }
                in_str = true;
            }
            b'"' => in_str = true,
            _ => {}
        }
        i += 1;
    }
    None
}

#[cfg(any(target_os = "windows", test))]
fn parse_object_slice(s: &str) -> Option<&str> {
    let bytes = s.as_bytes();
    if bytes.first() != Some(&b'{') {
        return None;
    }
    let mut depth = 0i32;
    let mut in_str = false;
    let mut escaped = false;
    for (i, &b) in bytes.iter().enumerate() {
        if in_str {
            if escaped {
                escaped = false;
            } else if b == b'\\' {
                escaped = true;
            } else if b == b'"' {
                in_str = false;
            }
            continue;
        }
        match b {
            b'{' => depth += 1,
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(&s[..=i]);
                }
            }
            b'"' => in_str = true,
            _ => {}
        }
    }
    None
}

#[cfg(any(target_os = "windows", test))]
fn safe_optional_https_url(raw: &str) -> Option<String> {
    let cleaned = raw.trim().replace("\\/", "/");
    if !cleaned.is_empty()
        && cleaned.starts_with("https://")
        && !cleaned.chars().any(char::is_control)
    {
        Some(cleaned)
    } else {
        None
    }
}

#[cfg(any(target_os = "windows", test))]
fn parse_array_objects(s: &str) -> Vec<&str> {
    let s = s.trim_start();
    let bytes = s.as_bytes();
    if bytes.first() != Some(&b'[') {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut array_depth = 0i32;
    let mut obj_depth = 0i32;
    let mut obj_start = None;
    let mut in_str = false;
    let mut escaped = false;
    for (i, &b) in bytes.iter().enumerate() {
        if in_str {
            if escaped {
                escaped = false;
            } else if b == b'\\' {
                escaped = true;
            } else if b == b'"' {
                in_str = false;
            }
            continue;
        }
        match b {
            b'"' => in_str = true,
            b'[' => array_depth += 1,
            b']' => {
                array_depth -= 1;
                if array_depth == 0 {
                    break;
                }
            }
            b'{' => {
                if array_depth == 1 && obj_depth == 0 {
                    obj_start = Some(i);
                }
                obj_depth += 1;
            }
            b'}' if obj_depth > 0 => {
                obj_depth -= 1;
                if array_depth == 1
                    && obj_depth == 0
                    && let Some(start) = obj_start.take()
                {
                    out.push(&s[start..=i]);
                }
            }
            _ => {}
        }
    }
    out
}

#[cfg(any(target_os = "windows", test))]
fn parse_str_value(s: &str) -> Option<String> {
    if s.as_bytes().first() != Some(&b'"') {
        return None;
    }
    let mut out = String::new();
    let mut escaped = false;
    for (i, ch) in s[1..].char_indices() {
        if escaped {
            match ch {
                '"' | '\\' | '/' => out.push(ch),
                'n' => out.push('\n'),
                'r' => out.push('\r'),
                't' => out.push('\t'),
                'u' => {
                    let start = 1 + i + 1;
                    if s.get(start..start + 4).is_some() {
                        return parse_str_unicode(&s[1..]);
                    }
                    out.push('?');
                }
                other => out.push(other),
            }
            escaped = false;
        } else if ch == '\\' {
            escaped = true;
        } else if ch == '"' {
            return Some(out);
        } else {
            out.push(ch);
        }
    }
    None
}

#[cfg(any(target_os = "windows", test))]
fn read_hex4(chars: &mut std::str::Chars<'_>) -> Option<Option<u32>> {
    let mut hex = String::with_capacity(4);
    for _ in 0..4 {
        hex.push(chars.next()?);
    }
    Some(u32::from_str_radix(&hex, 16).ok())
}

#[cfg(any(target_os = "windows", test))]
fn parse_str_unicode(rest: &str) -> Option<String> {
    let mut out = String::new();
    let mut chars = rest.chars();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            match chars.next()? {
                '"' => out.push('"'),
                '\\' => out.push('\\'),
                '/' => out.push('/'),
                'n' => out.push('\n'),
                'r' => out.push('\r'),
                't' => out.push('\t'),
                'u' => {
                    let Some(code) = read_hex4(&mut chars)? else {
                        continue;
                    };
                    if (0xD800..=0xDBFF).contains(&code) {
                        let mut ahead = chars.clone();
                        if ahead.next() == Some('\\')
                            && ahead.next() == Some('u')
                            && let Some(Some(low)) = read_hex4(&mut ahead)
                            && (0xDC00..=0xDFFF).contains(&low)
                        {
                            chars = ahead;
                            let scalar = 0x10000 + ((code - 0xD800) << 10) + (low - 0xDC00);
                            if let Some(c) = char::from_u32(scalar) {
                                out.push(c);
                            }
                        }
                    } else if !(0xDC00..=0xDFFF).contains(&code)
                        && let Some(c) = char::from_u32(code)
                    {
                        out.push(c);
                    }
                }
                other => out.push(other),
            }
        } else if ch == '"' {
            return Some(out);
        } else {
            out.push(ch);
        }
    }
    None
}

#[cfg(any(target_os = "windows", test))]
fn parse_bool_value(s: &str) -> Option<bool> {
    if s.starts_with("true") {
        Some(true)
    } else if s.starts_with("false") {
        Some(false)
    } else {
        None
    }
}

#[cfg(any(target_os = "windows", test))]
fn parse_u64_value(s: &str) -> Option<u64> {
    let digits_end = s.find(|c: char| !c.is_ascii_digit()).unwrap_or(s.len());
    if digits_end == 0 {
        return None;
    }
    s[..digits_end].parse().ok()
}

#[cfg(any(target_os = "windows", test))]
fn parse_i64_value(s: &str) -> Option<i64> {
    let s = s.trim_start();
    let neg = s.starts_with('-');
    let rest = if neg { &s[1..] } else { s };
    let digits_end = rest
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(rest.len());
    if digits_end == 0 {
        return None;
    }
    let end = if neg { digits_end + 1 } else { digits_end };
    s[..end].parse().ok()
}

#[cfg(any(target_os = "windows", test))]
pub(crate) fn parse_announcements_array(arr_slice: &str) -> Vec<Announcement> {
    let mut out = Vec::new();
    for obj in parse_array_objects(arr_slice) {
        let enabled = find_key_value(obj, "enabled")
            .and_then(parse_bool_value)
            .unwrap_or(true);
        if !enabled {
            continue;
        }
        let id = find_key_value(obj, "id")
            .and_then(parse_str_value)
            .unwrap_or_default();
        let title = find_key_value(obj, "title")
            .and_then(parse_str_value)
            .map(|s| s.trim().to_owned())
            .unwrap_or_default();
        let body = find_key_value(obj, "body")
            .and_then(parse_str_value)
            .filter(|s| !s.trim().is_empty())
            .or_else(|| {
                find_key_value(obj, "content")
                    .and_then(parse_str_value)
                    .filter(|s| !s.trim().is_empty())
            })
            .or_else(|| find_key_value(obj, "message").and_then(parse_str_value))
            .map(|s| s.trim().to_owned())
            .unwrap_or_default();
        if title.is_empty() && body.is_empty() {
            continue;
        }
        let priority = find_key_value(obj, "priority")
            .and_then(parse_i64_value)
            .unwrap_or(0)
            .clamp(i32::MIN as i64, i32::MAX as i64) as i32;
        let icon = find_key_value(obj, "icon")
            .and_then(parse_str_value)
            .filter(|s| !s.trim().is_empty())
            .or_else(|| {
                find_key_value(obj, "level")
                    .and_then(parse_str_value)
                    .filter(|s| !s.trim().is_empty())
            })
            .unwrap_or_else(|| "info".to_owned());
        let action_url = find_key_value(obj, "action_url")
            .and_then(parse_str_value)
            .and_then(|s| safe_optional_https_url(&s));
        out.push(Announcement {
            id,
            title,
            body,
            priority,
            action_url,
            icon,
        });
    }
    out.sort_by_key(|a| std::cmp::Reverse(a.priority));
    out
}

#[cfg(any(target_os = "windows", test))]
pub(crate) fn parse_announcements_response(json: &str) -> Option<Vec<Announcement>> {
    let root = json.trim();
    if !find_key_value(root, "ok").and_then(parse_bool_value)? {
        return None;
    }
    let data = find_key_value(root, "data").and_then(parse_object_slice)?;
    let arr = find_key_value(data, "announcements")?;
    if !arr.trim_start().starts_with('[') {
        return None;
    }
    Some(parse_announcements_array(arr))
}

#[cfg(target_os = "windows")]
fn bootstrap_has_announcements_key(json: &str) -> bool {
    let root = json.trim();
    find_key_value(root, "data")
        .and_then(parse_object_slice)
        .and_then(|data| find_key_value(data, "announcements"))
        .is_some()
}

#[cfg(any(target_os = "windows", test))]
pub(crate) fn parse_bootstrap_payload(json: &str, current_code: u32) -> Option<BootstrapPayload> {
    let root = json.trim();
    if !find_key_value(root, "ok").and_then(parse_bool_value)? {
        return None;
    }
    let data = find_key_value(root, "data").and_then(parse_object_slice)?;
    let force_top = find_key_value(data, "force_update")
        .and_then(parse_bool_value)
        .unwrap_or(false);
    let maint_obj = find_key_value(data, "maintenance").and_then(parse_object_slice);
    let maintenance = maint_obj
        .and_then(|m| find_key_value(m, "enabled"))
        .and_then(parse_bool_value)
        .unwrap_or(false);
    let maintenance_message = maint_obj
        .and_then(|m| find_key_value(m, "message"))
        .and_then(parse_str_value)
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty())
        .or_else(|| {
            find_key_value(data, "config")
                .and_then(parse_object_slice)
                .and_then(|cfg| find_key_value(cfg, "maintenance"))
                .and_then(parse_object_slice)
                .and_then(|m| find_key_value(m, "message"))
                .and_then(parse_str_value)
                .map(|s| s.trim().to_owned())
                .filter(|s| !s.is_empty())
        })
        .unwrap_or_default();
    let announcements = find_key_value(data, "announcements")
        .map(parse_announcements_array)
        .unwrap_or_default();

    let (state, changelog) =
        if let Some(update_obj) = find_key_value(data, "update").and_then(parse_object_slice) {
            let has_update = find_key_value(update_obj, "has_update")
                .and_then(parse_bool_value)
                .unwrap_or(false);
            let is_forced = find_key_value(update_obj, "is_forced")
                .and_then(parse_bool_value)
                .unwrap_or(false);
            let version_code = find_key_value(update_obj, "version_code")
                .and_then(parse_u64_value)
                .unwrap_or(0) as u32;
            let version_name = find_key_value(update_obj, "version_name")
                .and_then(parse_str_value)
                .unwrap_or_default();
            let file_size = find_key_value(update_obj, "file_size")
                .and_then(parse_u64_value)
                .unwrap_or(0);
            let raw_url = find_key_value(update_obj, "download_url")
                .and_then(parse_str_value)
                .unwrap_or_default();
            let sha256 = find_key_value(update_obj, "sha256")
                .and_then(parse_str_value)
                .unwrap_or_default()
                .to_ascii_lowercase();
            let changelog = find_key_value(update_obj, "changelog")
                .and_then(parse_str_value)
                .map(|s| s.trim().to_owned())
                .unwrap_or_default();

            let state = if (has_update || version_code > current_code) && !version_name.is_empty() {
                UpdateState::Available(UpdateInfo {
                    forced: is_forced || force_top,
                    version_code,
                    version_name,
                    download_url: safe_url(&raw_url),
                    file_size,
                    sha256,
                    changelog: changelog.clone(),
                })
            } else if maintenance {
                UpdateState::Maintenance
            } else {
                let latest = if version_name.is_empty() {
                    APP_VERSION_NAME.to_owned()
                } else {
                    version_name
                };
                UpdateState::UpToDate { latest }
            };
            (state, changelog)
        } else if maintenance {
            (UpdateState::Maintenance, String::new())
        } else {
            (
                UpdateState::UpToDate {
                    latest: APP_VERSION_NAME.to_owned(),
                },
                String::new(),
            )
        };

    Some(BootstrapPayload {
        state,
        announcements,
        maintenance_message,
        changelog,
    })
}

#[cfg(test)]
pub(crate) fn parse_bootstrap(json: &str, current_code: u32) -> Option<UpdateState> {
    parse_bootstrap_payload(json, current_code).map(|p| p.state)
}

#[cfg(target_os = "windows")]
struct DownloadJob {
    downloaded: std::sync::Arc<std::sync::atomic::AtomicU64>,
    total: std::sync::Arc<std::sync::atomic::AtomicU64>,
    threads: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    cf_accel: std::sync::Arc<std::sync::atomic::AtomicBool>,
    verifying: std::sync::Arc<std::sync::atomic::AtomicBool>,
    cancel: std::sync::Arc<std::sync::atomic::AtomicBool>,
    done_rx: std::sync::mpsc::Receiver<DownloadState>,
    last_bytes: u64,
    last_at: std::time::Instant,
    speed_bps: f64,
}

pub struct Updater {
    state: UpdateState,
    download: DownloadState,
    announcements: Vec<Announcement>,
    maintenance_message: String,
    changelog: String,
    auto_prompted: bool,
    auto_prompt_pending: bool,
    #[cfg(target_os = "windows")]
    rx: Option<std::sync::mpsc::Receiver<BootstrapPayload>>,
    #[cfg(target_os = "windows")]
    job: Option<DownloadJob>,
    #[cfg(target_arch = "wasm32")]
    last_wasm_status: i32,
}

impl Default for Updater {
    fn default() -> Self {
        Self {
            state: UpdateState::Idle,
            download: DownloadState::Idle,
            announcements: Vec::new(),
            maintenance_message: String::new(),
            changelog: String::new(),
            auto_prompted: false,
            auto_prompt_pending: false,
            #[cfg(target_os = "windows")]
            rx: None,
            #[cfg(target_os = "windows")]
            job: None,
            #[cfg(target_arch = "wasm32")]
            last_wasm_status: 0,
        }
    }
}

impl Updater {
    pub fn state(&self) -> &UpdateState {
        &self.state
    }
    pub fn download_state(&self) -> &DownloadState {
        &self.download
    }
    pub fn announcements(&self) -> &[Announcement] {
        &self.announcements
    }
    pub fn primary_announcement(&self) -> Option<&Announcement> {
        self.announcements.first()
    }
    pub fn maintenance_message(&self) -> &str {
        &self.maintenance_message
    }
    pub fn changelog(&self) -> &str {
        &self.changelog
    }
    pub fn take_auto_prompt(&mut self) -> bool {
        if self.auto_prompt_pending {
            self.auto_prompt_pending = false;
            true
        } else {
            false
        }
    }

    pub fn check(&mut self) {
        if matches!(self.state, UpdateState::Checking) {
            return;
        }
        self.state = UpdateState::Checking;
        #[cfg(target_os = "windows")]
        {
            let (tx, rx) = std::sync::mpsc::channel();
            self.rx = Some(rx);
            std::thread::spawn(move || {
                let result = win::fetch_bootstrap()
                    .and_then(|body| {
                        let mut payload = parse_bootstrap_payload(&body, APP_VERSION_CODE)?;
                        if !bootstrap_has_announcements_key(&body)
                            && let Some(extra) = win::fetch_announcements()
                                .and_then(|a| parse_announcements_response(&a))
                        {
                            payload.announcements = extra;
                        }
                        Some(payload)
                    })
                    .unwrap_or_else(|| BootstrapPayload {
                        state: UpdateState::Offline,
                        announcements: Vec::new(),
                        maintenance_message: String::new(),
                        changelog: String::new(),
                    });
                let _ = tx.send(result);
            });
        }
        #[cfg(target_arch = "wasm32")]
        unsafe {
            wasm::nanhu_update_check();
        }
        #[cfg(not(any(target_os = "windows", target_arch = "wasm32")))]
        {
            self.state = UpdateState::Offline;
        }
    }

    pub fn start_download(&mut self) {
        let info = match &self.state {
            UpdateState::Available(info) => info.clone(),
            _ => {
                self.open_download();
                return;
            }
        };
        if matches!(
            self.download,
            DownloadState::Downloading { .. } | DownloadState::Verifying
        ) {
            return;
        }
        #[cfg(target_os = "windows")]
        {
            use std::sync::{
                Arc,
                atomic::{AtomicBool, AtomicU64, AtomicUsize},
            };
            let downloaded = Arc::new(AtomicU64::new(0));
            let total = Arc::new(AtomicU64::new(info.file_size));
            let threads = Arc::new(AtomicUsize::new(CF_THREADS));
            let cf_accel = Arc::new(AtomicBool::new(false));
            let verifying = Arc::new(AtomicBool::new(false));
            let cancel = Arc::new(AtomicBool::new(false));
            let (tx, done_rx) = std::sync::mpsc::channel();
            let job = DownloadJob {
                downloaded: downloaded.clone(),
                total: total.clone(),
                threads: threads.clone(),
                cf_accel: cf_accel.clone(),
                verifying: verifying.clone(),
                cancel: cancel.clone(),
                done_rx,
                last_bytes: 0,
                last_at: std::time::Instant::now(),
                speed_bps: 0.,
            };
            self.download = DownloadState::Downloading {
                downloaded: 0,
                total: info.file_size,
                speed_bps: 0.,
                threads: CF_THREADS,
                cf_accel: false,
            };
            self.job = Some(job);
            std::thread::spawn(move || {
                let target_dir = win::updates_dir();
                let res = win::download_cf_accelerated(
                    &info,
                    &target_dir,
                    downloaded,
                    total,
                    threads,
                    cf_accel,
                    verifying,
                    cancel,
                );
                let _ = tx.send(res);
            });
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = info;
            self.open_download();
        }
    }

    pub fn cancel_download(&mut self) {
        #[cfg(target_os = "windows")]
        if let Some(job) = self.job.take() {
            job.cancel.store(true, std::sync::atomic::Ordering::Relaxed);
        }
        self.download = DownloadState::Idle;
    }

    pub fn install_and_restart(&self) -> bool {
        #[cfg(target_os = "windows")]
        if let DownloadState::ReadyToInstall { zip_path } = &self.download {
            return win::launch_self_updater(zip_path);
        }
        false
    }

    pub fn open_download_folder(&self) {
        #[cfg(target_os = "windows")]
        if let DownloadState::ReadyToInstall { zip_path } = &self.download {
            win::reveal_in_explorer(zip_path);
            return;
        }
        self.open_download();
    }

    pub fn poll(&mut self) {
        #[cfg(target_os = "windows")]
        {
            if let Some(rx) = &self.rx
                && let Ok(next) = rx.try_recv()
            {
                if matches!(next.state, UpdateState::Available(_)) && !self.auto_prompted {
                    self.auto_prompted = true;
                    self.auto_prompt_pending = true;
                }
                self.state = next.state;
                self.announcements = next.announcements;
                self.maintenance_message = next.maintenance_message;
                self.changelog = next.changelog;
                self.rx = None;
            }
            if let Some(job) = &mut self.job {
                use std::sync::atomic::Ordering::Relaxed;
                if let Ok(done) = job.done_rx.try_recv() {
                    self.download = done;
                    self.job = None;
                } else if job.verifying.load(Relaxed) {
                    self.download = DownloadState::Verifying;
                } else {
                    let cur = job.downloaded.load(Relaxed);
                    let tot = job.total.load(Relaxed);
                    let thr = job.threads.load(Relaxed);
                    let cf = job.cf_accel.load(Relaxed);
                    let elapsed = job.last_at.elapsed().as_secs_f64();
                    if elapsed >= 0.25 {
                        let inst = cur.saturating_sub(job.last_bytes) as f64 / elapsed;
                        job.speed_bps = if job.speed_bps == 0. {
                            inst
                        } else {
                            job.speed_bps * 0.65 + inst * 0.35
                        };
                        job.last_bytes = cur;
                        job.last_at = std::time::Instant::now();
                    }
                    self.download = DownloadState::Downloading {
                        downloaded: cur,
                        total: tot,
                        speed_bps: job.speed_bps,
                        threads: thr,
                        cf_accel: cf,
                    };
                }
            }
        }
        #[cfg(target_arch = "wasm32")]
        unsafe {
            let status = wasm::nanhu_update_status();
            if status != self.last_wasm_status {
                self.last_wasm_status = status;
                if (2..=5).contains(&status) {
                    self.changelog = wasm::read_changelog();
                    self.maintenance_message = wasm::read_maint_msg();
                    let title = wasm::read_notice_title();
                    let body = wasm::read_notice_body();
                    let has_url = wasm::nanhu_update_notice_has_url() != 0;
                    if !title.is_empty() || !body.is_empty() {
                        self.announcements = vec![Announcement {
                            id: String::new(),
                            title,
                            body,
                            priority: 0,
                            action_url: has_url.then(|| DOWNLOAD_PAGE_URL.to_owned()),
                            icon: "info".to_owned(),
                        }];
                    } else {
                        self.announcements.clear();
                    }
                } else if status == 6 {
                    self.announcements.clear();
                    self.maintenance_message.clear();
                    self.changelog.clear();
                }
            }
            let next = match status {
                1 => UpdateState::Checking,
                2 => {
                    let latest = wasm::read_version();
                    UpdateState::UpToDate {
                        latest: if latest.is_empty() {
                            APP_VERSION_NAME.to_owned()
                        } else {
                            latest
                        },
                    }
                }
                3 | 4 => UpdateState::Available(UpdateInfo {
                    forced: status == 4,
                    version_code: wasm::nanhu_update_code(),
                    version_name: wasm::read_version(),
                    download_url: DOWNLOAD_PAGE_URL.to_owned(),
                    file_size: (wasm::nanhu_update_size() as u64) * 1024,
                    sha256: String::new(),
                    changelog: self.changelog.clone(),
                }),
                5 => UpdateState::Maintenance,
                6 => UpdateState::Offline,
                _ => UpdateState::Idle,
            };
            if matches!(next, UpdateState::Available(_)) && !self.auto_prompted {
                self.auto_prompted = true;
                self.auto_prompt_pending = true;
            }
            self.state = next;
        }
    }

    pub fn open_announcement(&self, index: usize) {
        if let Some(url) = self
            .announcements
            .get(index)
            .and_then(|a| a.action_url.as_deref())
        {
            #[cfg(target_os = "windows")]
            {
                win::open_url(url);
                return;
            }
            #[cfg(target_arch = "wasm32")]
            unsafe {
                let _ = url;
                wasm::nanhu_open_notice_url();
                return;
            }
            #[cfg(not(any(target_os = "windows", target_arch = "wasm32")))]
            let _ = url;
        }
        self.open_download();
    }

    pub fn open_download(&self) {
        let url = match &self.state {
            UpdateState::Available(info) => safe_url(&info.download_url),
            _ => DOWNLOAD_PAGE_URL.to_owned(),
        };
        #[cfg(target_os = "windows")]
        win::open_url(&url);
        #[cfg(target_arch = "wasm32")]
        unsafe {
            let _ = url;
            wasm::nanhu_open_update();
        }
        #[cfg(not(any(target_os = "windows", target_arch = "wasm32")))]
        let _ = url;
    }
}

/// Fixed public links for the About page. No pack or network input.
#[derive(Clone, Copy)]
pub(crate) enum AboutLink {
    Profile,
    Repository,
}

impl AboutLink {
    pub(crate) const fn url(self) -> &'static str {
        match self {
            Self::Profile => "https://github.com/Liunian520",
            Self::Repository => "https://github.com/Liunian520/wuli-life-nanhu",
        }
    }

    pub(crate) fn open(self) {
        #[cfg(target_os = "windows")]
        win::open_url(self.url());
        #[cfg(target_arch = "wasm32")]
        wasm::nanhu_open_about(i32::from(matches!(self, Self::Repository)));
    }
}

// Only built-in destinations can leave the game. Packs never supply URLs.
pub(crate) fn open_workshop(proposal: bool) {
    #[cfg(target_os = "windows")]
    win::open_url(if proposal {
        "https://github.com/Liunian520/wuli-life-nanhu/issues/new?template=workshop.yml"
    } else {
        "https://github.com/Liunian520/wuli-life-nanhu/tree/main/workshop"
    });
    #[cfg(target_arch = "wasm32")]
    wasm::nanhu_open_workshop(proposal as i32);
    #[cfg(not(any(target_os = "windows", target_arch = "wasm32")))]
    let _ = proposal;
}

#[cfg(target_os = "windows")]
mod win {
    use super::*;
    use std::ffi::c_void;
    use std::io::{Seek, SeekFrom, Write};
    use std::os::windows::process::CommandExt;
    use std::path::{Path, PathBuf};
    use std::ptr::{null, null_mut};
    use std::sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering::Relaxed},
    };

    const INTERNET_OPEN_TYPE_PRECONFIG: u32 = 0;
    const INTERNET_OPTION_CONNECT_TIMEOUT: u32 = 2;
    const INTERNET_OPTION_SEND_TIMEOUT: u32 = 5;
    const INTERNET_OPTION_RECEIVE_TIMEOUT: u32 = 6;
    const INTERNET_OPTION_URL: u32 = 34;
    const INTERNET_OPTION_MAX_CONNS_PER_SERVER: u32 = 73;
    const INTERNET_OPTION_MAX_CONNS_PER_1_0_SERVER: u32 = 74;
    const INTERNET_FLAG_RELOAD: u32 = 0x8000_0000;
    const INTERNET_FLAG_NO_CACHE_WRITE: u32 = 0x0400_0000;
    const INTERNET_FLAG_SECURE: u32 = 0x0080_0000;
    const HTTP_QUERY_CONTENT_LENGTH: u32 = 5;
    const HTTP_QUERY_STATUS_CODE: u32 = 19;
    const HTTP_QUERY_CONTENT_RANGE: u32 = 53;
    const HTTP_QUERY_FLAG_NUMBER: u32 = 0x2000_0000;
    const MAX_RESPONSE_BYTES: usize = 65_536;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    #[link(name = "wininet")]
    unsafe extern "system" {
        fn InternetOpenA(
            agent: *const u8,
            access_type: u32,
            proxy: *const u8,
            proxy_bypass: *const u8,
            flags: u32,
        ) -> *mut c_void;
        fn InternetSetOptionA(
            internet: *mut c_void,
            option: u32,
            buffer: *const c_void,
            buffer_length: u32,
        ) -> i32;
        fn InternetQueryOptionA(
            internet: *mut c_void,
            option: u32,
            buffer: *mut c_void,
            buffer_length: *mut u32,
        ) -> i32;
        fn InternetOpenUrlA(
            internet: *mut c_void,
            url: *const u8,
            headers: *const u8,
            headers_length: u32,
            flags: u32,
            context: usize,
        ) -> *mut c_void;
        fn HttpQueryInfoA(
            file: *mut c_void,
            info_level: u32,
            buffer: *mut c_void,
            buffer_length: *mut u32,
            index: *mut u32,
        ) -> i32;
        fn InternetReadFile(
            file: *mut c_void,
            buffer: *mut u8,
            bytes_to_read: u32,
            bytes_read: *mut u32,
        ) -> i32;
        fn InternetCloseHandle(internet: *mut c_void) -> i32;
    }

    #[link(name = "shell32")]
    unsafe extern "system" {
        fn ShellExecuteW(
            hwnd: isize,
            operation: *const u16,
            file: *const u16,
            parameters: *const u16,
            directory: *const u16,
            show_cmd: i32,
        ) -> isize;
    }

    fn raise_wininet_conn_limit() {
        let max_conns: u32 = 16;
        // SAFETY: Global WinINet process option accepts a u32 buffer when handle is NULL.
        unsafe {
            for opt in [
                INTERNET_OPTION_MAX_CONNS_PER_SERVER,
                INTERNET_OPTION_MAX_CONNS_PER_1_0_SERVER,
            ] {
                InternetSetOptionA(null_mut(), opt, (&max_conns as *const u32).cast(), 4);
            }
        }
    }

    fn open_session(timeout_ms: u32) -> *mut c_void {
        let agent = format!("wuli-life-nanhu/{APP_VERSION_NAME}\0");
        // SAFETY: NUL-terminated buffer; timeout_ms lives on stack for duration of calls.
        unsafe {
            let net = InternetOpenA(
                agent.as_ptr(),
                INTERNET_OPEN_TYPE_PRECONFIG,
                null(),
                null(),
                0,
            );
            if net.is_null() {
                return null_mut();
            }
            for opt in [
                INTERNET_OPTION_CONNECT_TIMEOUT,
                INTERNET_OPTION_SEND_TIMEOUT,
                INTERNET_OPTION_RECEIVE_TIMEOUT,
            ] {
                InternetSetOptionA(net, opt, (&timeout_ms as *const u32).cast(), 4);
            }
            net
        }
    }

    unsafe fn query_status_code(h_url: *mut c_void) -> u32 {
        let mut status = 0u32;
        let mut len = 4u32;
        let mut idx = 0u32;
        if unsafe {
            HttpQueryInfoA(
                h_url,
                HTTP_QUERY_STATUS_CODE | HTTP_QUERY_FLAG_NUMBER,
                (&mut status as *mut u32).cast(),
                &mut len,
                &mut idx,
            )
        } != 0
        {
            status
        } else {
            0
        }
    }

    unsafe fn query_header_string(h_url: *mut c_void, info_level: u32) -> Option<String> {
        let mut buf = [0u8; 512];
        let mut len = buf.len() as u32;
        let mut idx = 0u32;
        if unsafe {
            HttpQueryInfoA(
                h_url,
                info_level,
                buf.as_mut_ptr().cast(),
                &mut len,
                &mut idx,
            )
        } != 0
        {
            String::from_utf8(buf[..len as usize].to_vec()).ok()
        } else {
            None
        }
    }

    unsafe fn query_resolved_url(h_url: *mut c_void) -> Option<String> {
        let mut buf = [0u8; 2048];
        let mut len = buf.len() as u32;
        if unsafe {
            InternetQueryOptionA(
                h_url,
                INTERNET_OPTION_URL,
                buf.as_mut_ptr().cast(),
                &mut len,
            )
        } != 0
        {
            let s = String::from_utf8_lossy(&buf[..len as usize])
                .trim_end_matches('\0')
                .to_owned();
            if s.starts_with("https://") {
                return Some(s);
            }
        }
        None
    }

    fn fetch_json(full_url: &str) -> Option<String> {
        let net = open_session(6000);
        if net.is_null() {
            return None;
        }
        let url = format!("{full_url}\0");
        let headers = format!(
            "X-App-Package: {APP_PACKAGE}\r\nX-App-Version-Code: {APP_VERSION_CODE}\r\nX-App-Version-Name: {APP_VERSION_NAME}\r\nAccept: application/json\r\n\0"
        );
        // SAFETY: All pointers reference valid NUL-terminated strings; handles closed on all paths.
        unsafe {
            let h_url = InternetOpenUrlA(
                net,
                url.as_ptr(),
                headers.as_ptr(),
                (headers.len() - 1) as u32,
                INTERNET_FLAG_RELOAD | INTERNET_FLAG_NO_CACHE_WRITE | INTERNET_FLAG_SECURE,
                0,
            );
            if h_url.is_null() {
                InternetCloseHandle(net);
                return None;
            }
            let mut body = Vec::new();
            let mut buf = [0u8; 4096];
            loop {
                let mut read = 0u32;
                if InternetReadFile(h_url, buf.as_mut_ptr(), buf.len() as u32, &mut read) == 0 {
                    InternetCloseHandle(h_url);
                    InternetCloseHandle(net);
                    return None;
                }
                if read == 0 {
                    break;
                }
                let take = (read as usize).min(MAX_RESPONSE_BYTES.saturating_sub(body.len()));
                body.extend_from_slice(&buf[..take]);
                if body.len() >= MAX_RESPONSE_BYTES {
                    break;
                }
            }
            InternetCloseHandle(h_url);
            InternetCloseHandle(net);
            String::from_utf8(body).ok()
        }
    }

    pub(super) fn fetch_bootstrap() -> Option<String> {
        fetch_json(&format!(
            "{BASE_URL}/api/v1/app/bootstrap?channel={APP_CHANNEL}"
        ))
    }

    pub(super) fn fetch_announcements() -> Option<String> {
        fetch_json(&format!(
            "{BASE_URL}/api/v1/app/announcements?channel={APP_CHANNEL}"
        ))
    }

    fn probe_download(url: &str, fallback_size: u64) -> Result<(String, u64, bool), String> {
        let safe = safe_url(url);
        let net = open_session(8000);
        if net.is_null() {
            return Err("无法初始化网络会话".into());
        }
        let url_c = format!("{safe}\0");
        let headers = "Range: bytes=0-0\r\nAccept-Encoding: identity\r\n\0";
        // SAFETY: Handles closed before returning; query buffers are stack-allocated.
        unsafe {
            let h_url = InternetOpenUrlA(
                net,
                url_c.as_ptr(),
                headers.as_ptr(),
                (headers.len() - 1) as u32,
                INTERNET_FLAG_RELOAD | INTERNET_FLAG_NO_CACHE_WRITE | INTERNET_FLAG_SECURE,
                0,
            );
            if h_url.is_null() {
                InternetCloseHandle(net);
                return Err("连接更新服务器失败".into());
            }
            let status = query_status_code(h_url);
            let resolved = query_resolved_url(h_url).unwrap_or(safe);
            let range_total = query_header_string(h_url, HTTP_QUERY_CONTENT_RANGE)
                .and_then(|s| parse_content_range_total(&s));
            let content_len = query_header_string(h_url, HTTP_QUERY_CONTENT_LENGTH)
                .and_then(|s| s.trim().parse::<u64>().ok());
            InternetCloseHandle(h_url);
            InternetCloseHandle(net);

            let total = range_total
                .or(content_len.filter(|&n| status == 200 && n > 1))
                .or(Some(fallback_size).filter(|&n| n > 0))
                .unwrap_or(0);
            let supports_range = status == 206 && total >= MIN_RANGE_BYTES;
            if status == 0 || status >= 400 {
                return Err(format!("下载链接响应异常 (HTTP {status})"));
            }
            Ok((resolved, total, supports_range))
        }
    }

    fn download_slice_with_retry(
        url: &str,
        part_path: &Path,
        start: u64,
        end: u64,
        downloaded: &AtomicU64,
        cancel: &AtomicBool,
    ) -> Result<(), String> {
        let mut written = 0u64;
        let expected = end - start + 1;
        let mut last_err = String::new();
        for attempt in 0..3 {
            if cancel.load(Relaxed) {
                return Err("已取消".into());
            }
            let cur_start = start + written;
            let net = open_session(15_000);
            if net.is_null() {
                last_err = "无法创建下载线程会话".into();
                continue;
            }
            let url_c = format!("{url}\0");
            let headers =
                format!("Range: bytes={cur_start}-{end}\r\nAccept-Encoding: identity\r\n\0");
            let mut file = match std::fs::OpenOptions::new().write(true).open(part_path) {
                Ok(f) => f,
                Err(e) => {
                    unsafe { InternetCloseHandle(net) };
                    return Err(format!("写入临时文件失败：{e}"));
                }
            };
            if let Err(e) = file.seek(SeekFrom::Start(cur_start)) {
                unsafe { InternetCloseHandle(net) };
                return Err(format!("定位文件失败：{e}"));
            }
            let result = unsafe {
                let h_url = InternetOpenUrlA(
                    net,
                    url_c.as_ptr(),
                    headers.as_ptr(),
                    (headers.len() - 1) as u32,
                    INTERNET_FLAG_RELOAD | INTERNET_FLAG_NO_CACHE_WRITE | INTERNET_FLAG_SECURE,
                    0,
                );
                if h_url.is_null() {
                    InternetCloseHandle(net);
                    last_err = format!("分片连接失败 (尝试 {}/3)", attempt + 1);
                    continue;
                }
                let status = query_status_code(h_url);
                if status != 206 {
                    InternetCloseHandle(h_url);
                    InternetCloseHandle(net);
                    last_err = format!("节点未返回 206 (HTTP {status})");
                    continue;
                }
                let mut buf = [0u8; 16 * 1024];
                let mut ok = Ok(());
                while written < expected {
                    if cancel.load(Relaxed) {
                        ok = Err("已取消".into());
                        break;
                    }
                    let remain = (expected - written).min(buf.len() as u64) as u32;
                    let mut read = 0u32;
                    if InternetReadFile(h_url, buf.as_mut_ptr(), remain, &mut read) == 0 {
                        ok = Err("读取网络流中断".into());
                        break;
                    }
                    if read == 0 {
                        break;
                    }
                    if let Err(e) = file.write_all(&buf[..read as usize]) {
                        ok = Err(format!("磁盘写入失败：{e}"));
                        break;
                    }
                    written += read as u64;
                    downloaded.fetch_add(read as u64, Relaxed);
                }
                InternetCloseHandle(h_url);
                InternetCloseHandle(net);
                ok
            };
            if result.is_ok() && written == expected {
                return Ok(());
            }
            if cancel.load(Relaxed) {
                return Err("已取消".into());
            }
            if let Err(e) = result {
                last_err = e;
            } else {
                last_err = "分片数据未收齐".into();
            }
            std::thread::sleep(std::time::Duration::from_millis(250 * (attempt + 1)));
        }
        Err(last_err)
    }

    fn download_single_stream(
        url: &str,
        part_path: &Path,
        downloaded: &AtomicU64,
        total: &AtomicU64,
        cancel: &AtomicBool,
    ) -> Result<(), String> {
        let net = open_session(15_000);
        if net.is_null() {
            return Err("无法初始化下载会话".into());
        }
        let url_c = format!("{url}\0");
        let headers = "Accept-Encoding: identity\r\n\0";
        let mut file =
            std::fs::File::create(part_path).map_err(|e| format!("创建临时文件失败：{e}"))?;
        // SAFETY: Handles closed before return; buffers are stack-owned.
        unsafe {
            let h_url = InternetOpenUrlA(
                net,
                url_c.as_ptr(),
                headers.as_ptr(),
                (headers.len() - 1) as u32,
                INTERNET_FLAG_RELOAD | INTERNET_FLAG_NO_CACHE_WRITE | INTERNET_FLAG_SECURE,
                0,
            );
            if h_url.is_null() {
                InternetCloseHandle(net);
                return Err("连接下载地址失败".into());
            }
            if let Some(len) = query_header_string(h_url, HTTP_QUERY_CONTENT_LENGTH)
                .and_then(|s| s.trim().parse::<u64>().ok())
                && len > 0
            {
                total.store(len, Relaxed);
            }
            let mut buf = [0u8; 16 * 1024];
            loop {
                if cancel.load(Relaxed) {
                    InternetCloseHandle(h_url);
                    InternetCloseHandle(net);
                    return Err("已取消".into());
                }
                let mut read = 0u32;
                if InternetReadFile(h_url, buf.as_mut_ptr(), buf.len() as u32, &mut read) == 0 {
                    InternetCloseHandle(h_url);
                    InternetCloseHandle(net);
                    return Err("下载中断，请重试".into());
                }
                if read == 0 {
                    break;
                }
                file.write_all(&buf[..read as usize])
                    .map_err(|e| format!("磁盘写入失败：{e}"))?;
                downloaded.fetch_add(read as u64, Relaxed);
            }
            InternetCloseHandle(h_url);
            InternetCloseHandle(net);
        }
        Ok(())
    }

    pub(super) fn updates_dir() -> PathBuf {
        std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir)
            .join(UPDATES_SUBDIR)
            .join("updates")
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn download_cf_accelerated(
        info: &UpdateInfo,
        target_dir: &Path,
        downloaded: Arc<AtomicU64>,
        total: Arc<AtomicU64>,
        threads: Arc<AtomicUsize>,
        cf_accel: Arc<AtomicBool>,
        verifying: Arc<AtomicBool>,
        cancel: Arc<AtomicBool>,
    ) -> DownloadState {
        if let Err(e) = std::fs::create_dir_all(target_dir) {
            return DownloadState::Failed(format!("无法创建下载目录：{e}"));
        }
        raise_wininet_conn_limit();
        let (resolved_url, file_total, use_range) =
            match probe_download(&info.download_url, info.file_size) {
                Ok(v) => v,
                Err(e) => return DownloadState::Failed(e),
            };
        if file_total > 0 {
            total.store(file_total, Relaxed);
        }
        let clean_ver: String = info
            .version_name
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '.' || *c == '-' || *c == '_')
            .collect();
        let zip_path = target_dir.join(format!("{ZIP_PREFIX}{clean_ver}.zip"));
        let part_path = target_dir.join(format!("{ZIP_PREFIX}{clean_ver}.zip.part"));

        let res = if use_range {
            let ranges = split_ranges(file_total, CF_THREADS);
            threads.store(ranges.len(), Relaxed);
            cf_accel.store(true, Relaxed);
            let prealloc = std::fs::File::create(&part_path).and_then(|f| f.set_len(file_total));
            if let Err(e) = prealloc {
                return DownloadState::Failed(format!("预分配文件失败：{e}"));
            }
            let mut handles = Vec::with_capacity(ranges.len());
            for (start, end) in ranges {
                let u = resolved_url.clone();
                let p = part_path.clone();
                let d = downloaded.clone();
                let c = cancel.clone();
                handles.push(std::thread::spawn(move || {
                    download_slice_with_retry(&u, &p, start, end, &d, &c)
                }));
            }
            let mut first_err = None;
            for h in handles {
                match h.join() {
                    Ok(Ok(())) => {}
                    Ok(Err(e)) => {
                        if first_err.is_none() {
                            first_err = Some(e);
                        }
                        cancel.store(true, Relaxed);
                    }
                    Err(_) => {
                        if first_err.is_none() {
                            first_err = Some("下载线程异常退出".into());
                        }
                        cancel.store(true, Relaxed);
                    }
                }
            }
            match first_err {
                None => Ok(()),
                Some(e) => Err(e),
            }
        } else {
            threads.store(1, Relaxed);
            cf_accel.store(false, Relaxed);
            download_single_stream(&resolved_url, &part_path, &downloaded, &total, &cancel)
        };

        if let Err(e) = res {
            let _ = std::fs::remove_file(&part_path);
            return if e == "已取消" {
                DownloadState::Idle
            } else {
                DownloadState::Failed(e)
            };
        }

        verifying.store(true, Relaxed);
        if !info.sha256.is_empty() {
            match sha256_file(&part_path) {
                Ok(actual) if actual.eq_ignore_ascii_case(&info.sha256) => {}
                Ok(_) => {
                    let _ = std::fs::remove_file(&part_path);
                    return DownloadState::Failed("校验失败：文件 SHA-256 不一致".into());
                }
                Err(e) => {
                    let _ = std::fs::remove_file(&part_path);
                    return DownloadState::Failed(format!("校验读取失败：{e}"));
                }
            }
        }
        let _ = std::fs::remove_file(&zip_path);
        if let Err(e) = std::fs::rename(&part_path, &zip_path) {
            return DownloadState::Failed(format!("保存安装包失败：{e}"));
        }
        DownloadState::ReadyToInstall {
            zip_path: zip_path.to_string_lossy().into_owned(),
        }
    }

    pub(super) const SELF_UPDATER_SCRIPT: &str = r#"param(
  [int]$OldPid,
  [string]$ZipPath,
  [string]$TargetExe,
  [string]$ExpectedExe,
  [string]$ExpectedEdition,
  [string]$ForbiddenExe,
  [string]$EditionLabel
)
$ErrorActionPreference = 'Stop'
for ($i = 0; $i -lt 30; $i++) {
  if (-not (Get-Process -Id $OldPid -ErrorAction SilentlyContinue)) { break }
  Start-Sleep -Milliseconds 500
}
$stage = Join-Path ([System.IO.Path]::GetDirectoryName($ZipPath)) ('stage-' + [System.Guid]::NewGuid().ToString('N'))
$targetDir = [System.IO.Path]::GetDirectoryName($TargetExe)
$backup = "$TargetExe.bak"
try {
  Expand-Archive -LiteralPath $ZipPath -DestinationPath $stage -Force
  if (-not [string]::IsNullOrWhiteSpace($ForbiddenExe)) {
    $badExe = Join-Path $stage $ForbiddenExe
    if (Test-Path -LiteralPath $badExe) {
      if ($ExpectedEdition -eq 'pro') {
        throw '已阻止开源版覆盖 Pro 版（更新包内含 nanhu.exe）'
      } else {
        throw '已阻止 Pro 版覆盖开源版（更新包内含 nanhu-pro.exe）'
      }
    }
  }
  $editionFile = Join-Path $stage 'edition.txt'
  if (Test-Path -LiteralPath $editionFile) {
    $pkgEdition = (Get-Content -LiteralPath $editionFile -Raw -Encoding UTF8).Trim().ToLowerInvariant()
    if ($pkgEdition -ne $ExpectedEdition.ToLowerInvariant()) {
      if ($ExpectedEdition -eq 'pro') {
        throw "已阻止开源版覆盖 Pro 版（edition.txt=$pkgEdition）"
      } else {
        throw "已阻止 Pro 版覆盖开源版（edition.txt=$pkgEdition）"
      }
    }
  }
  $newExe = Join-Path $stage $ExpectedExe
  if (-not (Test-Path -LiteralPath $newExe)) { throw "missing $ExpectedExe in update zip" }
  $destExe = Join-Path $targetDir $ExpectedExe
  if (Test-Path -LiteralPath $TargetExe) {
    Copy-Item -LiteralPath $TargetExe -Destination $backup -Force
  }
  Copy-Item -Path (Join-Path $stage '*') -Destination $targetDir -Recurse -Force
  Start-Process -FilePath $destExe -WorkingDirectory $targetDir
  if (Test-Path -LiteralPath $backup) { Remove-Item -LiteralPath $backup -Force -ErrorAction SilentlyContinue }
} catch {
  if ((Test-Path -LiteralPath $backup) -and -not (Test-Path -LiteralPath $TargetExe)) {
    Move-Item -LiteralPath $backup -Destination $TargetExe -Force -ErrorAction SilentlyContinue
  }
  Add-Type -AssemblyName System.Windows.Forms -ErrorAction SilentlyContinue
  [System.Windows.Forms.MessageBox]::Show("更新安装失败：$($_.Exception.Message)`n安装包位置：$ZipPath", "$EditionLabel 更新失败") | Out-Null
} finally {
  if (Test-Path -LiteralPath $stage) { Remove-Item -LiteralPath $stage -Recurse -Force -ErrorAction SilentlyContinue }
}
"#;

    pub(super) fn launch_self_updater(zip_path: &str) -> bool {
        let Ok(current_exe) = std::env::current_exe() else {
            return false;
        };
        let dir = updates_dir();
        if std::fs::create_dir_all(&dir).is_err() {
            return false;
        }
        let script_path = dir.join("apply-update.ps1");
        // Write with UTF-8 BOM so Windows PowerShell 5.1 reads Chinese paths & text reliably.
        let mut content = vec![0xEF, 0xBB, 0xBF];
        content.extend_from_slice(SELF_UPDATER_SCRIPT.as_bytes());
        if std::fs::write(&script_path, content).is_err() {
            return false;
        }
        let pid = std::process::id().to_string();
        std::process::Command::new("powershell.exe")
            .args([
                "-NoProfile",
                "-ExecutionPolicy",
                "Bypass",
                "-WindowStyle",
                "Hidden",
                "-File",
            ])
            .arg(&script_path)
            .args(["-OldPid", &pid, "-ZipPath", zip_path, "-TargetExe"])
            .arg(&current_exe)
            .args([
                "-ExpectedExe",
                EDITION_EXE,
                "-ExpectedEdition",
                EDITION_ID,
                "-ForbiddenExe",
                FORBIDDEN_OTHER_EXE,
                "-EditionLabel",
                EDITION_LABEL,
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .is_ok()
    }

    pub(super) fn reveal_in_explorer(zip_path: &str) {
        let _ = std::process::Command::new("explorer.exe")
            .arg(format!("/select,{zip_path}"))
            .spawn();
    }

    pub(super) fn open_url(url: &str) {
        let safe = safe_url(url);
        if !safe.starts_with("https://") {
            return;
        }
        let op: Vec<u16> = "open\0".encode_utf16().collect();
        let target: Vec<u16> = safe.encode_utf16().chain(std::iter::once(0)).collect();
        // SAFETY: Both strings are valid NUL-terminated UTF-16 buffers, and URL scheme is HTTPS-only.
        unsafe {
            ShellExecuteW(0, op.as_ptr(), target.as_ptr(), null_mut(), null_mut(), 1);
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod wasm {
    #[link(wasm_import_module = "env")]
    unsafe extern "C" {
        pub(super) fn nanhu_update_check();
        pub(super) fn nanhu_update_status() -> i32;
        pub(super) fn nanhu_update_version(ptr: *mut u8, cap: usize) -> usize;
        pub(super) fn nanhu_update_size() -> u32;
        pub(super) fn nanhu_update_code() -> u32;
        pub(super) fn nanhu_open_update();
        pub(super) safe fn nanhu_open_about(repository: i32);
        pub(super) safe fn nanhu_open_workshop(proposal: i32);
        pub(super) fn nanhu_update_notice_title(ptr: *mut u8, cap: usize) -> usize;
        pub(super) fn nanhu_update_notice_body(ptr: *mut u8, cap: usize) -> usize;
        pub(super) fn nanhu_update_notice_has_url() -> i32;
        pub(super) fn nanhu_update_changelog(ptr: *mut u8, cap: usize) -> usize;
        pub(super) fn nanhu_update_maint_msg(ptr: *mut u8, cap: usize) -> usize;
        pub(super) fn nanhu_open_notice_url();
    }

    unsafe fn read_buf<const N: usize>(f: unsafe extern "C" fn(*mut u8, usize) -> usize) -> String {
        let mut buf = [0u8; N];
        let n = unsafe { f(buf.as_mut_ptr(), buf.len()) }.min(buf.len());
        String::from_utf8_lossy(&buf[..n]).into_owned()
    }

    pub(super) unsafe fn read_version() -> String {
        unsafe { read_buf::<48>(nanhu_update_version) }
    }
    pub(super) unsafe fn read_notice_title() -> String {
        unsafe { read_buf::<256>(nanhu_update_notice_title) }
    }
    pub(super) unsafe fn read_notice_body() -> String {
        unsafe { read_buf::<1024>(nanhu_update_notice_body) }
    }
    pub(super) unsafe fn read_changelog() -> String {
        unsafe { read_buf::<1024>(nanhu_update_changelog) }
    }
    pub(super) unsafe fn read_maint_msg() -> String {
        unsafe { read_buf::<512>(nanhu_update_maint_msg) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_matches_nist_vectors() {
        assert_eq!(
            sha256_bytes(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            sha256_bytes(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            sha256_bytes(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
        );
    }

    #[test]
    fn split_ranges_covers_entire_file_without_gaps_or_overlap() {
        assert!(split_ranges(0, 8).is_empty());
        assert_eq!(split_ranges(100, 8), vec![(0, 99)]);
        assert_eq!(split_ranges(512 * 1024 - 1, 8), vec![(0, 512 * 1024 - 2)]);
        for total in [512 * 1024, 8_608_633, 100_000_000] {
            let ranges = split_ranges(total, 8);
            assert!(!ranges.is_empty() && ranges.len() <= 8);
            let mut next = 0u64;
            for (start, end) in ranges {
                assert_eq!(start, next);
                assert!(end >= start);
                next = end + 1;
            }
            assert_eq!(next, total);
        }
        assert_eq!(
            parse_content_range_total("bytes 0-0/8608633"),
            Some(8_608_633)
        );
        assert_eq!(parse_content_range_total("bytes 0-0/*"), None);
    }

    #[test]
    fn parses_available_forced_uptodate_maintenance_and_sanitizes_urls() {
        let avail = r#"{"ok":true,"data":{"maintenance":{"enabled":false},"update":{"has_update":true,"is_forced":false,"version_code":1200,"version_name":"1.2.0","file_size":5242880,"sha256":"1DC83163B4781E496A14B54B1D26066F0E6D4C25EA143954DE6C63E6A3FC6820","download_url":"https:\/\/app.liunianai.cn\/api\/v1\/app\/download\/999"},"force_update":false}}"#;
        assert_eq!(
            parse_bootstrap(avail, 1190),
            Some(UpdateState::Available(UpdateInfo {
                forced: false,
                version_code: 1200,
                version_name: "1.2.0".into(),
                download_url: "https://app.liunianai.cn/api/v1/app/download/999".into(),
                file_size: 5_242_880,
                sha256: "1dc83163b4781e496a14b54b1d26066f0e6d4c25ea143954de6c63e6a3fc6820".into(),
                changelog: String::new(),
            }))
        );

        let forced = r#"{"ok":true,"data":{"force_update":true,"maintenance":{"enabled":false},"update":{"has_update":true,"is_forced":false,"version_code":1300,"version_name":"1.3.0","file_size":1024,"download_url":"javascript:alert(1)"}}}"#;
        assert_eq!(
            parse_bootstrap(forced, 1190),
            Some(UpdateState::Available(UpdateInfo {
                forced: true,
                version_code: 1300,
                version_name: "1.3.0".into(),
                download_url: DOWNLOAD_PAGE_URL.into(),
                file_size: 1024,
                sha256: String::new(),
                changelog: String::new(),
            }))
        );

        let up_to_date = r#"{"ok":true,"data":{"maintenance":{"enabled":false},"force_update":false,"update":{"has_update":false,"version_code":1190,"version_name":"1.1.9"}}}"#;
        assert_eq!(
            parse_bootstrap(up_to_date, 1190),
            Some(UpdateState::UpToDate {
                latest: "1.1.9".into()
            })
        );

        let maint = r#"{"ok":true,"data":{"maintenance":{"enabled":true},"update":{"has_update":false,"version_code":1190,"version_name":"1.1.9"}}}"#;
        assert_eq!(parse_bootstrap(maint, 1190), Some(UpdateState::Maintenance));

        assert_eq!(parse_bootstrap("not json", 1190), None);
        assert_eq!(parse_bootstrap(r#"{"ok":false}"#, 1190), None);
        assert_eq!(safe_url("http://evil.example/a"), DOWNLOAD_PAGE_URL);
        assert_eq!(
            safe_url(r"https:\/\/app.liunianai.cn\/apps\/wuli-life-nanhu"),
            DOWNLOAD_PAGE_URL
        );
    }

    #[test]
    fn parses_bootstrap_payload_announcements_changelog_and_maintenance() {
        let json = r#"{
            "ok": true,
            "data": {
                "maintenance": {"enabled": false, "message": "例行维护中\u0021"},
                "announcements": [
                    {"id":"low","title":"低优","content":"来自 content 字段","enabled":true,"priority":5,"level":"warning","action_url":"http://insecure.example/x"},
                    {"id":"off","title":"已停用","body":"不应显示","enabled":false,"priority":999},
                    {"id":"empty","title":"","body":"","enabled":true,"priority":100},
                    {"id":"high","title":"\u6d41\u5e74\u516c\u544a \uD83D\uDE00","body":"\u65b0\u529f\u80fd\u5df2\u4e0a\u7ebf\uD83D","enabled":true,"priority":20,"icon":"success","action_url":"https:\/\/app.liunianai.cn\/apps\/wuli-life-nanhu"},
                    {"id":"bad_url","title":"控制字符","message":"来自 message 字段","priority":20,"action_url":"https://app.liunianai.cn/a\nb"}
                ],
                "update": {
                    "has_update": true,
                    "version_code": 1250,
                    "version_name": "1.2.5",
                    "file_size": 2048,
                    "download_url": "https:\/\/app.liunianai.cn\/api\/v1\/app\/download\/42",
                    "changelog": "\u4f18\u5316\u4e91\u7aef\u516c\u544a\n\u4fee\u590d\u5df2\u77e5\u95ee\u9898"
                }
            }
        }"#;
        let payload = parse_bootstrap_payload(json, 1200).expect("valid payload");
        assert_eq!(payload.maintenance_message, "例行维护中!");
        assert_eq!(payload.changelog, "优化云端公告\n修复已知问题");
        assert_eq!(
            payload.state,
            UpdateState::Available(UpdateInfo {
                forced: false,
                version_code: 1250,
                version_name: "1.2.5".into(),
                download_url: "https://app.liunianai.cn/api/v1/app/download/42".into(),
                file_size: 2048,
                sha256: String::new(),
                changelog: "优化云端公告\n修复已知问题".into(),
            })
        );
        assert_eq!(
            payload.announcements,
            vec![
                Announcement {
                    id: "high".into(),
                    title: "流年公告 \u{1F600}".into(),
                    body: "新功能已上线".into(),
                    priority: 20,
                    action_url: Some("https://app.liunianai.cn/apps/wuli-life-nanhu".into()),
                    icon: "success".into(),
                },
                Announcement {
                    id: "bad_url".into(),
                    title: "控制字符".into(),
                    body: "来自 message 字段".into(),
                    priority: 20,
                    action_url: None,
                    icon: "info".into(),
                },
                Announcement {
                    id: "low".into(),
                    title: "低优".into(),
                    body: "来自 content 字段".into(),
                    priority: 5,
                    action_url: None,
                    icon: "warning".into(),
                },
            ]
        );

        let fallback_cfg = r#"{"ok":true,"data":{"config":{"maintenance":{"message":"来自 config 的维护提示"}},"update":{"has_update":false,"version_code":1200,"version_name":"1.2.0","changelog":"常规修复"}}}"#;
        let p2 = parse_bootstrap_payload(fallback_cfg, 1200).expect("fallback payload");
        assert_eq!(p2.maintenance_message, "来自 config 的维护提示");
        assert_eq!(p2.changelog, "常规修复");
        assert!(p2.announcements.is_empty());
        assert_eq!(
            p2.state,
            UpdateState::UpToDate {
                latest: "1.2.0".into()
            }
        );

        assert_eq!(parse_i64_value("-12,"), Some(-12));
        assert_eq!(parse_i64_value("42"), Some(42));
        assert_eq!(parse_i64_value("abc"), None);
        assert_eq!(
            parse_array_objects(r#"[{"a":"}{[]","nested":{"k":1}},{"b":[1,{"c":2}]}]"#).len(),
            2
        );
    }

    #[test]
    fn parses_announcements_endpoint_response() {
        let json = r#"{
            "ok": true,
            "data": {
                "announcements": [
                    {"id":"n1","title":"通知一","body":"内容一","enabled":true,"placement":"capsule_top","priority":10,"auto_dismiss_ms":8000,"action_url":"https://app.liunianai.cn/n1","icon":"info","show_progress":true},
                    {"id":"n2","title":"置顶","body":"内容二","enabled":true,"priority":30,"icon":"warning","action_url":"javascript:alert(1)"},
                    {"id":"n3","title":"关闭","body":"内容三","enabled":false,"priority":99}
                ]
            }
        }"#;
        let items = parse_announcements_response(json).expect("valid announcements");
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].id, "n2");
        assert_eq!(items[0].icon, "warning");
        assert_eq!(items[0].action_url, None);
        assert_eq!(items[1].id, "n1");
        assert_eq!(
            items[1].action_url.as_deref(),
            Some("https://app.liunianai.cn/n1")
        );

        assert_eq!(
            parse_announcements_response(r#"{"ok":false,"data":{"announcements":[]}}"#),
            None
        );
        assert_eq!(
            parse_announcements_response(r#"{"ok":true,"data":{}}"#),
            None
        );
        assert_eq!(
            parse_announcements_response(r#"{"ok":true,"data":{"announcements":[]}}"#),
            Some(Vec::new())
        );
    }

    #[test]
    fn edition_updater_constants_and_mutual_exclusion_guard() {
        #[cfg(not(pro_edition))]
        {
            assert_eq!(APP_PACKAGE, "cn.liunianai.wulilife.nanhu");
            assert_eq!(EDITION_ID, "standard");
            assert_eq!(EDITION_EXE, "nanhu.exe");
            assert_eq!(FORBIDDEN_OTHER_EXE, "nanhu-pro.exe");
            assert_eq!(UPDATES_SUBDIR, "Nanhu");
            assert_eq!(ZIP_PREFIX, "wuli-life-nanhu-v");
        }
        #[cfg(pro_edition)]
        {
            assert_eq!(APP_PACKAGE, "cn.liunianai.wulilife.nanhu.pro");
            assert_eq!(EDITION_ID, "pro");
            assert_eq!(EDITION_EXE, "nanhu-pro.exe");
            assert_eq!(FORBIDDEN_OTHER_EXE, "nanhu.exe");
            assert_eq!(UPDATES_SUBDIR, "NanhuPro");
            assert_eq!(ZIP_PREFIX, "wuli-life-nanhu-pro-v");
        }
        #[cfg(target_os = "windows")]
        {
            assert!(win::SELF_UPDATER_SCRIPT.contains("$ExpectedExe"));
            assert!(win::SELF_UPDATER_SCRIPT.contains("$ExpectedEdition"));
            assert!(win::SELF_UPDATER_SCRIPT.contains("$ForbiddenExe"));
            assert!(win::SELF_UPDATER_SCRIPT.contains("edition.txt"));
            assert!(win::SELF_UPDATER_SCRIPT.contains("已阻止开源版覆盖 Pro 版"));
            assert!(win::SELF_UPDATER_SCRIPT.contains("已阻止 Pro 版覆盖开源版"));
        }
    }

    #[cfg(target_os = "windows")]
    #[test]
    #[ignore = "live network check against app.liunianai.cn / Cloudflare R2"]
    fn live_cf_8_thread_download_verifies_sha256() {
        let dir = std::env::temp_dir().join("nanhu-cf-live-test");
        let _ = std::fs::remove_dir_all(&dir);
        let url = std::env::var("NANHU_TEST_URL")
            .unwrap_or_else(|_| "https://app.liunianai.cn/api/v1/app/download/371".into());
        let expected_sha = std::env::var("NANHU_TEST_SHA256").unwrap_or_default();
        let info = UpdateInfo {
            forced: false,
            version_code: 1180,
            version_name: "live-test".into(),
            download_url: url,
            file_size: 0,
            sha256: expected_sha,
            changelog: String::new(),
        };
        let t0 = std::time::Instant::now();
        let downloaded = std::sync::Arc::new(std::sync::atomic::AtomicU64::new(0));
        let total = std::sync::Arc::new(std::sync::atomic::AtomicU64::new(0));
        let threads = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let cf = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let verifying = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let cancel = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let res = win::download_cf_accelerated(
            &info,
            &dir,
            downloaded.clone(),
            total.clone(),
            threads.clone(),
            cf.clone(),
            verifying,
            cancel,
        );
        let secs = t0.elapsed().as_secs_f64().max(0.001);
        let bytes = downloaded.load(std::sync::atomic::Ordering::Relaxed);
        let mbps = bytes as f64 / (1024. * 1024.) / secs;
        println!(
            "CF_TEST bytes={bytes} threads={} cf_accel={} secs={secs:.2} speed_MBs={mbps:.2} res={res:?}",
            threads.load(std::sync::atomic::Ordering::Relaxed),
            cf.load(std::sync::atomic::Ordering::Relaxed)
        );
        let _ = std::fs::remove_dir_all(&dir);
        assert!(matches!(res, DownloadState::ReadyToInstall { .. }));
        assert!(cf.load(std::sync::atomic::Ordering::Relaxed));
        assert_eq!(
            threads.load(std::sync::atomic::Ordering::Relaxed),
            CF_THREADS
        );
    }
}
