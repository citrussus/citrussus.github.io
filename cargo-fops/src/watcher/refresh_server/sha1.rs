use std::array;

/// implementation of sha-1 algorithm based on https://en.wikipedia.org/wiki/SHA-1
pub fn hash_to_b64(s: &str) -> [u8; 28] {
    let bytes = s.as_bytes();

    // Initialize characters
    let mut h0: u32 = 0x67452301;
    let mut h1: u32 = 0xEFCDAB89;
    let mut h2: u32 = 0x98BADCFE;
    let mut h3: u32 = 0x10325476;
    let mut h4: u32 = 0xC3D2E1F0;

    let ml = bytes.len() as u64 * 8;

    // Pre-processing
    let mut message = bytes.to_vec();
    message.push(0x80);

    let remainder = message.len() % 64;
    let next_multiple = if remainder < 56 { 56 } else { 120 };
    message.extend(vec![0; next_multiple - remainder]);

    message.extend(ml.to_be_bytes());

    // Process the message in successive 512-bit chunks:
    for chunk in message.as_chunks::<64>().0 {
        let mut w_iter = chunk
            .as_chunks::<4>()
            .0
            .iter()
            .map(|chunk| u32::from_be_bytes(*chunk));

        let mut w: [u32; 80] = array::from_fn(|_| w_iter.next().unwrap_or(0));
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }

        let mut a = h0;
        let mut b = h1;
        let mut c = h2;
        let mut d = h3;
        let mut e = h4;

        for (i, wi) in w.iter().enumerate() {
            let (f, k) = match i {
                0..20 => ((b & c) | (!b & d), 0x5A827999),
                20..40 => (b ^ c ^ d, 0x6ED9EBA1),
                40..60 => (((b & c) | (b & d) | (c & d)), 0x8F1BBCDC),
                60..80 => (b ^ c ^ d, 0xCA62C1D6),
                _ => unreachable!(),
            };

            (a, e, d, c, b) = (
                (a.rotate_left(5))
                    .wrapping_add(f)
                    .wrapping_add(e)
                    .wrapping_add(k)
                    .wrapping_add(*wi),
                d,
                c,
                b.rotate_left(30),
                a,
            );
        }

        h0 = h0.wrapping_add(a);
        h1 = h1.wrapping_add(b);
        h2 = h2.wrapping_add(c);
        h3 = h3.wrapping_add(d);
        h4 = h4.wrapping_add(e);
    }

    bytes_to_base64(
        [h0, h1, h2, h3, h4]
            .map(|h| h.to_be_bytes())
            .into_iter()
            .flatten(),
    )
    .try_into()
    .unwrap()
}

const B64: &[u8; 65] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/=";

fn bytes_to_base64(bytes: impl Iterator<Item = u8>) -> Vec<u8> {
    let bytes = bytes.collect::<Vec<u8>>();

    let (chunks, remainder) = bytes.as_chunks::<3>();

    chunks
        .iter()
        .flat_map(|[a, b, c]| {
            [
                a >> 2,
                (a & 0b00000011) << 4 | b >> 4,
                (b & 0b00001111) << 2 | c >> 6,
                c & 0b00111111,
            ]
        })
        .chain(match remainder {
            [a, b] => vec![
                a >> 2,
                (a & 0b00000011) << 4 | b >> 4,
                (b & 0b00001111) << 2,
                64,
            ],
            [a] => vec![a >> 2, (a & 0b00000011) << 4, 64, 64],
            [] => vec![],
            _ => unreachable!(),
        })
        .map(|i| B64[i as usize])
        .collect()
}

#[cfg(test)]
mod test {
    use crate::watcher::refresh_server::sha1::hash_to_b64;

    #[test]
    fn wikipedia_examples() {
        assert_eq!(
            hash_to_b64("The quick brown fox jumps over the lazy dog"),
            *b"L9ThxnotKPzthJ7hu3bnORuT6xI=",
        );

        assert_eq!(
            hash_to_b64("The quick brown fox jumps over the lazy cog"),
            *b"3p8sf9JeGzr60+haC9F9mxANtLM=",
        );

        assert_eq!(hash_to_b64(""), *b"2jmj7l5rSw0yVb/vlWAYkK/YBwk=");
    }
}
