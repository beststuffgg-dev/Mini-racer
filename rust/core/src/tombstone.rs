//! Reads the record Android keeps of a native crash, which is a protocol
//! buffer. The numbers are those of `debuggerd/proto/tombstone.proto`.

use std::fmt::Write;

enum Value<'a> {
    Number(u64),
    Bytes(&'a [u8]),
}

/// The fields of one message, up to the first thing that makes no sense.
struct Fields<'a>(&'a [u8]);

impl Fields<'_> {
    fn number(&mut self) -> Option<u64> {
        let mut value = 0;
        for shift in (0..64).step_by(7) {
            let (byte, rest) = self.0.split_first()?;
            self.0 = rest;
            value |= u64::from(byte & 0x7f) << shift;
            if byte & 0x80 == 0 {
                return Some(value);
            }
        }
        None
    }
}

impl<'a> Iterator for Fields<'a> {
    type Item = (u64, Value<'a>);

    fn next(&mut self) -> Option<Self::Item> {
        let tag = self.number()?;
        let length = match tag & 7 {
            0 => return Some((tag >> 3, Value::Number(self.number()?))),
            1 => 8,
            2 => usize::try_from(self.number()?).ok()?,
            5 => 4,
            _ => return None,
        };
        let (bytes, rest) = self.0.split_at_checked(length)?;
        self.0 = rest;
        Some((tag >> 3, Value::Bytes(bytes)))
    }
}

fn number(message: &[u8], field: u64) -> u64 {
    Fields(message)
        .find_map(|(id, value)| match value {
            Value::Number(n) if id == field => Some(n),
            _ => None,
        })
        .unwrap_or(0)
}

fn all(message: &[u8], field: u64) -> impl Iterator<Item = &[u8]> {
    Fields(message).filter_map(move |(id, value)| match value {
        Value::Bytes(bytes) if id == field => Some(bytes),
        _ => None,
    })
}

fn text(message: &[u8], field: u64) -> String {
    let bytes = all(message, field).next().unwrap_or_default();
    String::from_utf8_lossy(bytes).into_owned()
}

/// Says which thread crashed and where, with what was logged just before.
pub fn describe(record: &[u8]) -> String {
    const FRAMES: usize = 24;
    const LOG_LINES: usize = 25;
    let mut out = String::new();
    // Writing to a string cannot fail.
    let _ = writeln!(out, "{}, up {} s", text(record, 2), number(record, 20));
    if let Some(signal) = all(record, 10).next() {
        let _ = writeln!(
            out,
            "{} {} at {:#x}",
            text(signal, 2),
            text(signal, 4),
            number(signal, 9)
        );
    }
    for cause in all(record, 15) {
        let _ = writeln!(out, "cause: {}", text(cause, 1));
    }
    let abort = text(record, 14);
    if !abort.is_empty() {
        let _ = writeln!(out, "abort: {abort}");
    }
    let crashed = number(record, 6);
    let thread = all(record, 16)
        .find(|entry| number(entry, 1) == crashed)
        .and_then(|entry| all(entry, 2).next());
    if let Some(thread) = thread {
        let _ = writeln!(out, "thread {}", text(thread, 2));
        for frame in all(thread, 4).take(FRAMES) {
            let file = text(frame, 6);
            let file = file.rsplit('/').next().unwrap_or_default();
            let _ = writeln!(
                out,
                "  {file} {:#x} {}+{}",
                number(frame, 1),
                text(frame, 4),
                number(frame, 5)
            );
        }
    }
    for log in all(record, 18) {
        let lines: Vec<&[u8]> = all(log, 2).collect();
        let _ = writeln!(out, "log {}", text(log, 1));
        for line in &lines[lines.len().saturating_sub(LOG_LINES)..] {
            let _ = writeln!(out, "  {}: {}", text(line, 5), text(line, 6));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn varint(mut n: u64) -> Vec<u8> {
        let mut out = Vec::new();
        while n > 0x7f {
            out.push(n as u8 | 0x80);
            n >>= 7;
        }
        out.push(n as u8);
        out
    }

    fn num(field: u64, n: u64) -> Vec<u8> {
        [varint(field << 3), varint(n)].concat()
    }

    fn sub(field: u64, bytes: &[u8]) -> Vec<u8> {
        [
            varint(field << 3 | 2),
            varint(bytes.len() as u64),
            bytes.to_vec(),
        ]
        .concat()
    }

    fn thread(id: u64, name: &str, file: &str) -> Vec<u8> {
        let frame = [
            num(1, 0xabc12),
            sub(4, b"vkDoIt"),
            num(5, 40),
            sub(6, file.as_bytes()),
        ];
        let thread = [num(1, id), sub(2, name.as_bytes()), sub(4, &frame.concat())];
        sub(16, &[num(1, id), sub(2, &thread.concat())].concat())
    }

    #[test]
    fn finds_the_thread_that_crashed() {
        let signal = [
            num(1, 11),
            sub(2, b"SIGSEGV"),
            sub(4, b"SEGV_MAPERR"),
            num(9, 0x18),
        ];
        let record = [
            sub(2, b"google/phone"),
            num(6, 702),
            sub(10, &signal.concat()),
            thread(701, "idle", "/system/lib64/libc.so"),
            thread(702, "GLThread", "/vendor/lib64/hw/vulkan.powervr.so"),
        ]
        .concat();
        let said = describe(&record);
        assert!(said.contains("SIGSEGV SEGV_MAPERR at 0x18"), "{said}");
        assert!(said.contains("thread GLThread"), "{said}");
        assert!(
            said.contains("vulkan.powervr.so 0xabc12 vkDoIt+40"),
            "{said}"
        );
        assert!(!said.contains("libc.so"), "{said}");
        // Damaged records must not do harm.
        for end in 0..record.len() {
            describe(&record[..end]);
        }
        describe(&[0xff; 64]);
    }
}
