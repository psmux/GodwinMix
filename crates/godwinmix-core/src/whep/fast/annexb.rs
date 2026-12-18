//! H.264 in Annex B form, as the fast mode hands it to WebCodecs: the NAL
//! units of an access unit, and the codec string its parameter set gives.

/// The WebCodecs codec string of an H.264 access unit in Annex B form,
/// read off its sequence parameter set: `avc1.` then profile, constraint
/// flags and level, two hex digits each.
pub fn codec_of(au: &[u8]) -> Option<String> {
    nals(au).find(|n| n.first().is_some_and(|b| b & 0x1f == 7) && n.len() >= 4).map(|sps| format!("avc1.{:02x}{:02x}{:02x}", sps[1], sps[2], sps[3]))
}

/// The NAL units of an Annex B buffer, start codes taken off.
pub fn nals(au: &[u8]) -> impl Iterator<Item = &[u8]> {
    let mut starts = Vec::new();
    let mut i = 0;
    while i + 3 <= au.len() {
        if au[i] == 0 && au[i + 1] == 0 && au[i + 2] == 1 {
            starts.push(i + 3);
            i += 3;
        } else {
            i += 1;
        }
    }
    let ends: Vec<usize> = starts.iter().skip(1).map(|s| s - 3).chain(std::iter::once(au.len())).collect();
    starts.into_iter().zip(ends).map(move |(s, e)| {
        let mut e = e;
        while e > s && au[e - 1] == 0 {
            e -= 1;
        }
        &au[s..e]
    })
}
