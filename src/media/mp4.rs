//! The part of the MP4 format that is needed for one video track.
//!
//! Tarang has muxers and demuxers, too. But those of tarang 1.0 leave out the decoder
//! configuration of H.264 (`avcC`), without which other programs cannot play a file and files
//! of other programs cannot be decoded, and only read the first track, which can be audio.

use std::io::{Read, Seek, SeekFrom, Write};

use tarang::core::VideoCodec;

use crate::error::{JoshuaError, Result};

/// Larger tables or samples are taken for a broken file.
const MAX_BOX_BYTES: u64 = 64 * 1024 * 1024;
/// More samples are taken for a broken file: this is a day at 100 frames per second.
const MAX_SAMPLES: usize = 10_000_000;

const START_CODE: [u8; 4] = [0, 0, 0, 1];

/// Types of H.264 NAL units.
mod nal {
    pub const KEY_FRAME: u8 = 5;
    pub const SPS: u8 = 7;
    pub const PPS: u8 = 8;
}

pub(super) fn mp4_error(message: impl Into<String>) -> JoshuaError {
    JoshuaError::MediaError(message.into())
}

/// A sample is a compressed frame.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Sample {
    offset: u64,
    size: u32,
    /// When it is shown, in units of the timescale.
    time: i64,
}

/// The video track of an MP4 file.
#[derive(Debug)]
pub(super) struct Mp4Reader<R> {
    reader: R,
    pub codec: VideoCodec,
    pub width: u32,
    pub height: u32,
    pub duration_secs: f64,
    timescale: u32,
    samples: std::vec::IntoIter<Sample>,
    pub sample_count: usize,
    first_time: i64,
    avc: Option<AvcConfig>,
}

impl<R: Read + Seek> Mp4Reader<R> {
    pub fn new(mut reader: R) -> Result<Self> {
        let moov = read_moov(&mut reader)?;
        let mut fragmented = false;
        for (kind, content) in Boxes(&moov) {
            fragmented |= &kind == b"mvex";
            if &kind == b"trak"
                && let Some(track) = parse_video_track(content)?
            {
                let Track {
                    codec,
                    width,
                    height,
                    timescale,
                    duration,
                    samples,
                    avc,
                } = track;
                if samples.is_empty() {
                    break;
                }
                return Ok(Self {
                    reader,
                    codec,
                    width,
                    height,
                    timescale,
                    duration_secs: duration as f64 / f64::from(timescale),
                    first_time: samples.iter().map(|s| s.time).min().unwrap_or(0),
                    sample_count: samples.len(),
                    samples: samples.into_iter(),
                    avc,
                });
            }
        }
        Err(mp4_error(if fragmented {
            "fragmented MP4 files are not supported"
        } else {
            "the file has no video"
        }))
    }

    /// The next compressed frame, in the form that decoders take, and when it is shown in
    /// seconds.
    pub fn next_sample(&mut self) -> Result<Option<(Vec<u8>, f64)>> {
        let first = self.samples.len() == self.sample_count;
        let Some(sample) = self.samples.next() else {
            return Ok(None);
        };
        self.reader.seek(SeekFrom::Start(sample.offset))?;
        let mut data = vec![0; sample.size as usize];
        self.reader.read_exact(&mut data)?;
        if let Some(avc) = &self.avc {
            data = avc.to_annex_b(&data, first)?;
        }
        let time = (sample.time - self.first_time) as f64 / f64::from(self.timescale);
        Ok(Some((data, time)))
    }
}

/// Find the `moov` box, which describes the file, and read it.
fn read_moov(reader: &mut (impl Read + Seek)) -> Result<Vec<u8>> {
    let end = reader.seek(SeekFrom::End(0))?;
    let mut position = 0;
    while position + 8 <= end {
        reader.seek(SeekFrom::Start(position))?;
        let mut header = [0; 16];
        reader.read_exact(&mut header[..8])?;
        let mut header_size = 8;
        let mut size = u64::from(be_u32(&header, 0));
        if size == 1 {
            reader.read_exact(&mut header[8..])?;
            header_size = 16;
            size = be_u64(&header, 8);
        } else if size == 0 {
            size = end - position;
        }
        let is_mp4 = position > 0 || &header[4..8] == b"ftyp";
        if !is_mp4 || size < header_size || size > end - position {
            return Err(mp4_error("not an MP4 file, or a broken one"));
        }
        if &header[4..8] == b"moov" {
            let size = size - header_size;
            if size > MAX_BOX_BYTES {
                return Err(mp4_error("the description of the MP4 file is too large"));
            }
            let mut content = vec![0; size as usize];
            reader.read_exact(&mut content)?;
            return Ok(content);
        }
        position += size;
    }
    Err(mp4_error("not an MP4 file, or a broken one"))
}

/// The boxes in a box: type and content. Ends at the first broken one.
struct Boxes<'a>(&'a [u8]);

impl<'a> Iterator for Boxes<'a> {
    type Item = ([u8; 4], &'a [u8]);

    fn next(&mut self) -> Option<Self::Item> {
        let (header, _) = self.0.split_first_chunk::<8>()?;
        let size = be_u32(header, 0) as usize;
        let content = self.0.get(8..size)?;
        self.0 = &self.0[size..];
        Some(([header[4], header[5], header[6], header[7]], content))
    }
}

fn find<'a>(content: &'a [u8], path: &[&[u8; 4]]) -> Option<&'a [u8]> {
    path.iter().try_fold(content, |content, kind| {
        Boxes(content).find(|(k, _)| k == *kind).map(|(_, c)| c)
    })
}

struct Track {
    codec: VideoCodec,
    width: u32,
    height: u32,
    timescale: u32,
    duration: u64,
    samples: Vec<Sample>,
    avc: Option<AvcConfig>,
}

/// `None` if the track is not a video.
fn parse_video_track(trak: &[u8]) -> Result<Option<Track>> {
    let missing = |what: &str| mp4_error(format!("broken MP4 file: no valid {what}"));
    let mdia = find(trak, &[b"mdia"]).ok_or_else(|| missing("mdia"))?;
    if find(mdia, &[b"hdlr"]).and_then(|hdlr| hdlr.get(8..12)) != Some(b"vide") {
        return Ok(None);
    }

    let mdhd = find(mdia, &[b"mdhd"]).ok_or_else(|| missing("mdhd"))?;
    let (timescale, duration) = match (mdhd.first(), mdhd.len()) {
        (Some(0), 20..) => (be_u32(mdhd, 12), u64::from(be_u32(mdhd, 16))),
        (Some(1), 32..) => (be_u32(mdhd, 20), be_u64(mdhd, 24)),
        _ => return Err(missing("mdhd")),
    };
    if timescale == 0 {
        return Err(missing("timescale"));
    }

    let stbl = find(mdia, &[b"minf", b"stbl"]).ok_or_else(|| missing("stbl"))?;
    let stsd = find(stbl, &[b"stsd"]).ok_or_else(|| missing("stsd"))?;
    let (format, entry) = stsd
        .get(8..)
        .and_then(|entries| Boxes(entries).next())
        .filter(|(_, entry)| entry.len() >= 78)
        .ok_or_else(|| missing("stsd"))?;
    let (codec, avc) = match &format {
        b"avc1" | b"avc3" => {
            let avcc = find(&entry[78..], &[b"avcC"]).ok_or_else(|| missing("avcC"))?;
            (VideoCodec::H264, Some(AvcConfig::parse(avcc)?))
        }
        b"hvc1" | b"hev1" => (VideoCodec::H265, None),
        b"av01" => (VideoCodec::Av1, None),
        b"vp08" => (VideoCodec::Vp8, None),
        b"vp09" => (VideoCodec::Vp9, None),
        other => {
            let format = String::from_utf8_lossy(other);
            return Err(mp4_error(format!("unknown video format '{format}'")));
        }
    };
    Ok(Some(Track {
        codec,
        width: u32::from(u16::from_be_bytes([entry[24], entry[25]])),
        height: u32::from(u16::from_be_bytes([entry[26], entry[27]])),
        timescale,
        duration,
        samples: parse_samples(stbl)?,
        avc,
    }))
}

/// Put the tables together that say where each sample is and when it is shown.
fn parse_samples(stbl: &[u8]) -> Result<Vec<Sample>> {
    let broken = || mp4_error("broken MP4 file: its sample tables are not valid");
    // Rows of `columns` numbers, after a header of `skip` bytes that ends with their count.
    let table = |kind: &[u8; 4], skip: usize, columns: usize| -> Result<Vec<&[u8]>> {
        let content = find(stbl, &[kind]).ok_or_else(broken)?;
        let rows = content.get(skip..).ok_or_else(broken)?;
        let count = be_u32(content, skip - 4) as usize;
        let rows: Vec<_> = rows.chunks_exact(4 * columns).take(count).collect();
        if rows.len() == count && count <= MAX_SAMPLES {
            Ok(rows)
        } else {
            Err(broken())
        }
    };

    let stsz = find(stbl, &[b"stsz"])
        .filter(|c| c.len() >= 12)
        .ok_or_else(broken)?;
    let sizes: Vec<u32> = match be_u32(stsz, 4) {
        0 => table(b"stsz", 12, 1)?
            .iter()
            .map(|r| be_u32(r, 0))
            .collect(),
        size => {
            let count = be_u32(stsz, 8) as usize;
            if count > MAX_SAMPLES {
                return Err(broken());
            }
            vec![size; count]
        }
    };
    if sizes.iter().any(|size| u64::from(*size) > MAX_BOX_BYTES) {
        return Err(broken());
    }

    let chunks: Vec<u64> = if find(stbl, &[b"co64"]).is_some() {
        table(b"co64", 8, 2)?.iter().map(|r| be_u64(r, 0)).collect()
    } else {
        let rows = table(b"stco", 8, 1)?;
        rows.iter().map(|r| u64::from(be_u32(r, 0))).collect()
    };
    // Rows: from this chunk on (counted from 1), there are so many samples in each.
    let runs = table(b"stsc", 8, 3)?;

    let mut samples = Vec::with_capacity(sizes.len());
    let mut run = 0;
    for (chunk, start) in chunks.iter().enumerate() {
        while runs
            .get(run + 1)
            .is_some_and(|next| be_u32(next, 0) as usize <= chunk + 1)
        {
            run += 1;
        }
        let in_chunk = runs.get(run).map_or(0, |r| be_u32(r, 4) as usize);
        let mut offset = *start;
        for size in sizes.iter().skip(samples.len()).take(in_chunk) {
            samples.push(Sample {
                offset,
                size: *size,
                time: 0,
            });
            offset = offset.checked_add(u64::from(*size)).ok_or_else(broken)?;
        }
    }
    if samples.len() != sizes.len() {
        return Err(broken());
    }

    // Decoding time, as differences. Then how much later a sample is shown, if at all.
    let mut time = 0_i64;
    let mut index = 0;
    for row in table(b"stts", 8, 2)? {
        for sample in samples.iter_mut().skip(index).take(be_u32(row, 0) as usize) {
            sample.time = time;
            time += i64::from(be_u32(row, 4));
            index += 1;
        }
    }
    if find(stbl, &[b"ctts"]).is_some() {
        let mut index = 0;
        for row in table(b"ctts", 8, 2)? {
            for sample in samples.iter_mut().skip(index).take(be_u32(row, 0) as usize) {
                sample.time += i64::from(be_u32(row, 4).cast_signed());
                index += 1;
            }
        }
    }
    Ok(samples)
}

/// What a decoder has to know before the first frame of an H.264 video.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct AvcConfig {
    /// Bytes in front of each NAL unit that hold its length.
    length_size: usize,
    /// SPS and PPS units.
    parameters: Vec<Vec<u8>>,
}

impl AvcConfig {
    fn parse(avcc: &[u8]) -> Result<Self> {
        let parse = || {
            let mut config = Self {
                length_size: usize::from(avcc.get(4)? & 3) + 1,
                parameters: Vec::new(),
            };
            let mut rest = avcc.get(5..)?;
            for mask in [0x1F, 0xFF] {
                let (count, after) = rest.split_first()?;
                rest = after;
                for _ in 0..count & mask {
                    let (size, after) = rest.split_first_chunk::<2>()?;
                    let size = usize::from(u16::from_be_bytes(*size));
                    config.parameters.push(after.get(..size)?.to_vec());
                    rest = &after[size..];
                }
            }
            Some(config)
        };
        parse().ok_or_else(|| mp4_error("broken MP4 file: no valid avcC"))
    }

    /// In MP4, NAL units have their length in front. Decoders take them with start codes.
    fn to_annex_b(&self, sample: &[u8], with_parameters: bool) -> Result<Vec<u8>> {
        let mut out = Vec::with_capacity(sample.len() + 64);
        if with_parameters {
            for unit in &self.parameters {
                out.extend_from_slice(&START_CODE);
                out.extend_from_slice(unit);
            }
        }
        let mut rest = sample;
        while !rest.is_empty() {
            let unit = rest
                .split_at_checked(self.length_size)
                .and_then(|(length, after)| {
                    let length = length.iter().fold(0, |n, b| n << 8 | usize::from(*b));
                    after.split_at_checked(length)
                });
            let (unit, after) = unit.ok_or_else(|| mp4_error("broken frame in the MP4 file"))?;
            out.extend_from_slice(&START_CODE);
            out.extend_from_slice(unit);
            rest = after;
        }
        Ok(out)
    }
}

/// The NAL units between start codes.
fn annex_b_units(data: &[u8]) -> Vec<&[u8]> {
    let mut starts: Vec<(usize, usize)> = Vec::new(); // of the start code, and after it
    let mut i = 0;
    while i + 3 <= data.len() {
        if data[i..i + 3] == [0, 0, 1] {
            let code = if i > 0 && data[i - 1] == 0 { i - 1 } else { i };
            starts.push((code, i + 3));
            i += 3;
        } else {
            i += 1;
        }
    }
    starts
        .iter()
        .enumerate()
        .map(|(n, (_, start))| {
            let end = starts.get(n + 1).map_or(data.len(), |(code, _)| *code);
            &data[*start..end.max(*start)]
        })
        .filter(|unit| !unit.is_empty())
        .collect()
}

/// Writes an MP4 file with one H.264 track.
#[derive(Debug)]
pub(super) struct Mp4Writer<W> {
    writer: W,
    width: u32,
    height: u32,
    fps: u32,
    /// Where the `mdat` box starts, and where the next sample goes.
    mdat: u64,
    end: u64,
    sps: Vec<u8>,
    pps: Vec<u8>,
    samples: Vec<Written>,
}

/// A frame that was written.
#[derive(Debug)]
struct Written {
    offset: u64,
    size: u32,
    /// In frames: more than 1 if the encoder has left out the ones after it.
    duration: u32,
    key_frame: bool,
}

impl<W: Write + Seek> Mp4Writer<W> {
    pub fn new(mut writer: W, width: u32, height: u32, fps: u32) -> Result<Self> {
        let ftyp = make_box(b"ftyp", &[b"isom\0\0\x02\0", b"isomiso2avc1mp41"]);
        writer.write_all(&ftyp)?;
        let mdat = ftyp.len() as u64;
        // A size of 1 means that the real one follows in 64 bits. It is not known yet.
        writer.write_all(b"\0\0\0\x01mdat\0\0\0\0\0\0\0\0")?;
        Ok(Self {
            writer,
            width,
            height,
            fps,
            mdat,
            end: mdat + 16,
            sps: Vec::new(),
            pps: Vec::new(),
            samples: Vec::new(),
        })
    }

    /// Add a frame as it comes from the encoder. If that has left it out, the one before is
    /// shown for longer.
    pub fn write_frame(&mut self, annex_b: &[u8]) -> Result<()> {
        let mut sample = Vec::with_capacity(annex_b.len());
        let mut key_frame = false;
        for unit in annex_b_units(annex_b) {
            match unit[0] & 0x1F {
                nal::SPS => self.sps = unit.to_vec(),
                nal::PPS => self.pps = unit.to_vec(),
                kind => {
                    key_frame |= kind == nal::KEY_FRAME;
                    sample.extend_from_slice(&(unit.len() as u32).to_be_bytes());
                    sample.extend_from_slice(unit);
                }
            }
        }
        if sample.is_empty() {
            if let Some(last) = self.samples.last_mut() {
                last.duration += 1;
            }
            return Ok(());
        }
        self.writer.write_all(&sample)?;
        self.samples.push(Written {
            offset: self.end,
            size: sample.len() as u32,
            duration: 1,
            key_frame,
        });
        self.end += sample.len() as u64;
        Ok(())
    }

    /// Write the description of the video, and return the writer.
    pub fn finish(mut self) -> Result<W> {
        if self.samples.is_empty() || self.sps.len() < 4 || self.pps.is_empty() {
            return Err(mp4_error("the video has no frames"));
        }
        let moov = self.moov();
        self.writer.write_all(&moov)?;
        self.writer.seek(SeekFrom::Start(self.mdat + 8))?;
        self.writer
            .write_all(&(self.end - self.mdat).to_be_bytes())?;
        self.writer.seek(SeekFrom::End(0))?;
        self.writer.flush()?;
        Ok(self.writer)
    }

    fn moov(&self) -> Vec<u8> {
        const MATRIX: [u32; 9] = [0x10000, 0, 0, 0, 0x10000, 0, 0, 0, 0x4000_0000];
        let frames: u32 = self.samples.iter().map(|s| s.duration).sum();
        let count = self.samples.len() as u32;
        let (width, height) = (self.width as u16, self.height as u16);

        let mvhd = make_box(
            b"mvhd",
            &[
                &words(&[0, 0, 0, self.fps, frames, 0x10000, 0x0100_0000, 0, 0]),
                &words(&MATRIX),
                &words(&[0, 0, 0, 0, 0, 0, 2]),
            ],
        );
        let tkhd = make_box(
            b"tkhd",
            &[
                // Flags: enabled, in the movie, in the preview.
                &words(&[7, 0, 0, 1, 0, frames, 0, 0, 0, 0]),
                &words(&MATRIX),
                &words(&[self.width << 16, self.height << 16]),
            ],
        );
        let mdhd = make_box(
            b"mdhd",
            &[&words(&[0, 0, 0, self.fps, frames, 0x55C4_0000])], // no language
        );
        let hdlr = make_box(
            b"hdlr",
            &[&words(&[0, 0]), b"vide", &words(&[0, 0, 0]), b"joshua\0"],
        );
        let vmhd = make_box(b"vmhd", &[&words(&[1, 0, 0])]);
        let dref = make_box(
            b"dref",
            &[&words(&[0, 1]), &make_box(b"url ", &[&words(&[1])])],
        );
        let dinf = make_box(b"dinf", &[&dref]);

        let avcc = make_box(
            b"avcC",
            &[
                // Version, profile, constraints, level, 4 bytes per length, 1 SPS.
                &[1, self.sps[1], self.sps[2], self.sps[3], 0xFF, 0xE1],
                &(self.sps.len() as u16).to_be_bytes(),
                &self.sps,
                &[1],
                &(self.pps.len() as u16).to_be_bytes(),
                &self.pps,
            ],
        );
        let avc1 = make_box(
            b"avc1",
            &[
                &[0, 0, 0, 0, 0, 0, 0, 1],
                &[0; 16],
                &width.to_be_bytes(),
                &height.to_be_bytes(),
                &words(&[0x0048_0000, 0x0048_0000, 0]), // 72 dpi
                &[0, 1],                                // one frame per sample
                &[0; 32],                               // name of the encoder
                &[0, 24, 0xFF, 0xFF],
                &avcc,
            ],
        );
        let stsd = make_box(b"stsd", &[&words(&[0, 1]), &avc1]);
        let rows = |row: fn(&Written) -> Vec<u8>| -> Vec<u8> {
            self.samples.iter().flat_map(row).collect()
        };
        let stts = make_box(
            b"stts",
            &[&words(&[0, count]), &rows(|s| words(&[1, s.duration]))],
        );
        let key_frames: Vec<u32> = (1..)
            .zip(&self.samples)
            .filter_map(|(number, s)| s.key_frame.then_some(number))
            .collect();
        let stss = make_box(
            b"stss",
            &[&words(&[0, key_frames.len() as u32]), &words(&key_frames)],
        );
        let stsc = make_box(b"stsc", &[&words(&[0, 1, 1, 1, 1])]);
        let stsz = make_box(
            b"stsz",
            &[&words(&[0, 0, count]), &rows(|s| words(&[s.size]))],
        );
        let co64 = make_box(
            b"co64",
            &[
                &words(&[0, count]),
                &rows(|s| s.offset.to_be_bytes().to_vec()),
            ],
        );
        let stbl = make_box(b"stbl", &[&stsd, &stts, &stss, &stsc, &stsz, &co64]);
        let minf = make_box(b"minf", &[&vmhd, &dinf, &stbl]);
        let mdia = make_box(b"mdia", &[&mdhd, &hdlr, &minf]);
        let trak = make_box(b"trak", &[&tkhd, &mdia]);
        make_box(b"moov", &[&mvhd, &trak])
    }
}

fn make_box(kind: &[u8; 4], parts: &[&[u8]]) -> Vec<u8> {
    let content = parts.concat();
    let size = (content.len() + 8) as u32;
    [&size.to_be_bytes(), kind.as_slice(), &content].concat()
}

fn words(values: &[u32]) -> Vec<u8> {
    values.iter().flat_map(|v| v.to_be_bytes()).collect()
}

/// The number at a position. 0 if the data ends before.
fn be_u32(data: &[u8], at: usize) -> u32 {
    data.get(at..)
        .and_then(|d| d.first_chunk())
        .map_or(0, |bytes| u32::from_be_bytes(*bytes))
}

fn be_u64(data: &[u8], at: usize) -> u64 {
    data.get(at..)
        .and_then(|d| d.first_chunk())
        .map_or(0, |bytes| u64::from_be_bytes(*bytes))
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::*;

    #[test]
    fn units_are_split_at_start_codes() {
        let data = [0, 0, 0, 1, 7, 1, 0, 0, 1, 8, 2, 0, 0, 0, 1, 5, 0, 3];
        let units = annex_b_units(&data);
        assert_eq!(units, [&[7, 1][..], &[8, 2], &[5, 0, 3]]);
        assert!(annex_b_units(&[1, 2, 3]).is_empty());
        assert!(annex_b_units(&[0, 0, 1]).is_empty());
    }

    fn small_file() -> Vec<u8> {
        let mut writer = Mp4Writer::new(Cursor::new(Vec::new()), 64, 32, 10).unwrap();
        let first = [
            &START_CODE[..],
            &[7, 66, 0, 10, 9],
            &START_CODE,
            &[8, 1],
            &START_CODE,
            &[5, 1, 2],
        ];
        writer.write_frame(&first.concat()).unwrap();
        writer.write_frame(&[]).unwrap(); // left out by the encoder
        writer
            .write_frame(&[&START_CODE[..], &[1, 3]].concat())
            .unwrap();
        writer.finish().unwrap().into_inner()
    }

    #[test]
    fn written_file_can_be_read() {
        let mut reader = Mp4Reader::new(Cursor::new(small_file())).unwrap();
        assert_eq!(reader.codec, VideoCodec::H264);
        assert_eq!((reader.width, reader.height), (64, 32));
        assert_eq!((reader.sample_count, reader.duration_secs), (2, 0.3));
        let (data, time) = reader.next_sample().unwrap().unwrap();
        assert_eq!(time, 0.0);
        let units = annex_b_units(&data);
        assert_eq!(units, [&[7, 66, 0, 10, 9][..], &[8, 1], &[5, 1, 2]]);
        let (data, time) = reader.next_sample().unwrap().unwrap();
        assert_eq!((annex_b_units(&data), time), (vec![&[1, 3][..]], 0.2));
        assert!(reader.next_sample().unwrap().is_none());
    }

    #[test]
    fn broken_files_are_errors() {
        // Neither cut off anywhere nor with any byte changed may a file cause a panic.
        let read = |file: Vec<u8>| -> Result<()> {
            let mut reader = Mp4Reader::new(Cursor::new(file))?;
            while reader.next_sample()?.is_some() {}
            Ok(())
        };
        let file = small_file();
        read(file.clone()).unwrap();
        for length in 0..file.len() {
            assert!(read(file[..length].to_vec()).is_err(), "{length}");
        }
        for i in 0..file.len() {
            for value in [0, 1, 0x7F, 0xFF] {
                let mut changed = file.clone();
                changed[i] = value;
                let _ = read(changed);
            }
        }
        assert!(read(b"RIFF this is not an MP4 file".to_vec()).is_err());
    }

    #[test]
    fn video_without_frames_is_an_error() {
        let writer = Mp4Writer::new(Cursor::new(Vec::new()), 64, 32, 10).unwrap();
        assert!(writer.finish().is_err());
    }
}
