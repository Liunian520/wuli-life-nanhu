//! Lossless character batches from tools/pack_mesh.py. A level can be skipped
//! by length alone, without inflating other levels or retaining a second mesh.
use macroquad::prelude::Texture2D;

pub(crate) fn decode_texture(data: &[u8]) -> image::RgbaImage {
    let mut decoder = decoder(data);
    let (w, h) = decoder.dimensions();
    let mut pixels = image::RgbaImage::new(w, h);
    decoder
        .read_image(pixels.as_mut())
        .expect("verified game texture");
    pixels
}

pub(crate) fn decoder(data: &[u8]) -> image_webp::WebPDecoder<std::io::Cursor<&[u8]>> {
    // Lossless VP8L with an RGBA output hint. Never allocate from unchecked
    // dimensions or let the decoder expand to a second, temporary RGB plane.
    let decoder = image_webp::WebPDecoder::new(std::io::Cursor::new(data)).expect("packed WebP");
    let (w, h) = decoder.dimensions();
    assert!(decoder.has_alpha() && (1..=2048).contains(&w) && (1..=2048).contains(&h));
    decoder
}

pub(crate) fn texture(data: &[u8]) -> Texture2D {
    let pixels = decode_texture(data);
    Texture2D::from_rgba8(
        pixels.width() as u16,
        pixels.height() as u16,
        pixels.as_raw(),
    )
}

pub(crate) struct Batch<'a> {
    pub vertices: usize,
    pub faces: usize,
    flags: u32,
    bytes: &'a [u8],
}

pub(crate) fn mesh<'a>(bytes: &'a [u8], tag: &[u8; 4]) -> &'a [u8] {
    bytes
        .strip_prefix(b"NMZ1")
        .and_then(|p| p.strip_prefix(tag))
        .expect("packed mesh header")
}

pub(crate) fn next<'a>(data: &mut &'a [u8]) -> Batch<'a> {
    let (header, tail) = data.split_at(12);
    let (bytes, rest) = tail.split_at(u32::from_le_bytes(header[8..].try_into().unwrap()) as usize);
    *data = rest;
    Batch {
        vertices: u16::from_le_bytes(header[0..2].try_into().unwrap()) as usize,
        faces: u16::from_le_bytes(header[2..4].try_into().unwrap()) as usize,
        flags: u32::from_le_bytes(header[4..8].try_into().unwrap()),
        bytes,
    }
}

impl Batch<'_> {
    pub fn decode<const V: usize, const F: usize>(&self) -> Vec<u8> {
        let size = self.vertices * V + self.faces * F;
        assert!(size <= 512 * 1024);
        let data = miniz_oxide::inflate::decompress_to_vec_zlib_with_limit(self.bytes, size)
            .expect("packed mesh data");
        assert_eq!(data.len(), size);
        let mut output = vec![0; size];
        let split = self.vertices * V;
        let (v, f) = output.split_at_mut(split);
        restore::<V>(&data[..split], v, self.flags);
        restore::<F>(&data[split..], f, self.flags >> V);
        output
    }
}

fn restore<const N: usize>(data: &[u8], output: &mut [u8], flags: u32) {
    let (records, tail) = output.as_chunks_mut::<N>();
    assert!(tail.is_empty() && data.len() == records.len() * N);
    if records.is_empty() {
        return;
    }
    for (lane, bytes) in data.chunks_exact(records.len()).enumerate() {
        let mut last = 0u8;
        let delta = flags & (1 << lane) != 0;
        for (record, &b) in records.iter_mut().zip(bytes) {
            last = if delta { last.wrapping_add(b) } else { b };
            record[lane] = last;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    // Rebuild the original exporter streams, including every index and LOD.
    fn check<const V: usize, const F: usize>(input: &[u8], tag: &[u8; 4], expected: &str) {
        let mut data = mesh(input, tag);
        let mut raw = tag.to_vec();
        let mut remaining = 0;
        while !data.is_empty() {
            if tag == b"NLF1" {
                if remaining == 0 {
                    raw.extend_from_slice(&data[..2]);
                    remaining = u16::from_le_bytes(data[..2].try_into().unwrap());
                    data = &data[2..];
                }
                remaining -= 1;
                raw.push(data[0]);
                data = &data[1..];
            }
            raw.extend_from_slice(&data[..4]);
            let b = next(&mut data);
            raw.extend(b.decode::<V, F>());
        }
        assert_eq!(remaining, 0);
        assert_eq!(crate::update::sha256_bytes(&raw), expected);
    }
    #[test]
    fn original_character_streams_are_exact() {
        check::<12, 2>(
            include_bytes!("../assets/little.mesh"),
            b"NLF1",
            "abfb2b833a192fa40427da5f25a5a6ad7b62ab0f16b6b115ea34cffc4b9f0216",
        );
        check::<14, 2>(
            include_bytes!("../assets/naiwa.mesh"),
            b"NHF1",
            "441a71eebbde7667ec7ad47fd73de4506a591403ab9695a2f6f7c60bba8eb0b1",
        );
        #[cfg(local_guest)]
        check::<12, 9>(
            include_bytes!("../assets/visitors/guest.mesh"),
            b"MJG2",
            "aea027b43c7d5434579b046c604d138f4c631ea762456c4a3ea671d7bd180e9a",
        );
        #[cfg(local_mj)]
        check::<12, 9>(
            include_bytes!("../assets/visitors/mj.mesh"),
            b"MJR1",
            "6694e18ed740c651884237c19a0b24038d5d8d1ac5a5fd6f1ea902ac98354057",
        );
    }
}

#[test]
fn original_rgba_planes_are_exact() {
    // SHA-256 over RGBA8 before lossless encoding, including fully transparent pixels.
    let textures: &[(&[u8], &str)] = &[
        (
            include_bytes!("../assets/fx_rune_circle.webp"),
            "d0c94e35645b9618df16bc45bd4e6c1f418ddf1de73d1cfa5770c63a8b63fc96",
        ),
        (
            include_bytes!("../assets/fx_projectile_orb.webp"),
            "7209970ee4e7f80f62206f67b408fa9de408625a6fb0c86fc7c119007a1125a8",
        ),
        (
            include_bytes!("../assets/fx_beam_ribbon.webp"),
            "4a906816f2fa60bd6c14ba33ead7c5fdc8382daac2289c8fcf57eb02042e83b1",
        ),
        (
            include_bytes!("../assets/fx_smoke_explosion.webp"),
            "1b63479fcf679154b707d252451286c7c05d6b8ea345b572b4d198c338287674",
        ),
        (
            include_bytes!("../assets/frog_skin.webp"),
            "0f3f7f10c0b6cc7a3fc8b1fa347e04192c5af5d9cfabee8ffdb377aa6ba153a6",
        ),
        (
            include_bytes!("../assets/firearms_atlas.webp"),
            "2af9a12dcdb97aa5fdee351e5fd070d6b7ddb6256cbb892545bef542e4db6cbd",
        ),
        (
            include_bytes!("../assets/rubble_atlas.webp"),
            "be4ad5f68e3e71a68bc0dc1305dc0aba69e3da59a53fda0cf77599b5e841fa5c",
        ),
        (
            include_bytes!("../assets/invasion_icons_atlas.webp"),
            "a528bc52fb3da02181b12bba541766b5f791f5adac979d7d68d10c5f6cb5596a",
        ),
        (
            include_bytes!("../assets/ir_scope_overlay.webp"),
            "3ae74fad37332ccd2e32ff2c48a65c62375f9e616e2b6cf5bbfb34685d0d94cf",
        ),
        (
            include_bytes!("../assets/boss_emblem_atlas.webp"),
            "22987831f4e01f87a18ff42f8cb8b82bd1a168e4a5a033555533a7815388b553",
        ),
        (
            include_bytes!("../assets/fx_sonic_wave.webp"),
            "7e9c8be001f0a174ed9ed90125ce236599669ba83f68d6d1a52ad789d62c3009",
        ),
        (
            include_bytes!("../assets/terrain_traits_atlas.webp"),
            "bf422fe6551b918fc921f3f06d6ff3b991c9891acabb26fea12525317c11580c",
        ),
        (
            include_bytes!("../assets/naiwa.webp"),
            "495b42cbe16a5e05e3470b6046af0d1471d8a54ddae87fea2e9b39c1b2a28ead",
        ),
        (
            include_bytes!("../assets/sky_panorama.webp"),
            "9b7dcca339404b670ed82545959f2e6a78622b63b55b4b302ccd0c64fd4b2741",
        ),
        (
            include_bytes!("../assets/flora_garden.webp"),
            "b4ba4e63ea1589a33239b6028df1b5f11b87373902abbfe87fe387aef406e15b",
        ),
        (
            include_bytes!("../assets/flora_lake.webp"),
            "c598f878dd73ce29b402acd881a8d87d1aac90217838f53d64c066599e39dd75",
        ),
        (
            include_bytes!("../assets/wildlife_atlas.webp"),
            "c7aeddb04d19e645494247277923c6c844ef7a737b68a26bfc8c65be87336dfd",
        ),
        (
            include_bytes!("../assets/nanhu.webp"),
            "386421c7f28e0d32f43469f9d3a4f6e32f941f4d9c8bbccfbcbe81156ac4b25c",
        ),
    ];
    for &(bytes, expected) in textures {
        let pixels = decode_texture(bytes);
        assert_eq!(crate::update::sha256_bytes(&pixels), expected);
    }
}
