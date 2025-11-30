#![feature(slice_split_once, portable_simd)]

use {
  core::f64,
  libc::{c_int, c_void, madvise, memchr},
  std::{
    collections::{BTreeMap, HashMap},
    fs::File,
    hash::{BuildHasher, Hasher},
    os::fd::AsRawFd,
    ptr::null_mut,
    simd::{cmp::SimdPartialEq, u8x64}
  }
};

const SEMICOLONS: u8x64 = u8x64::splat(b';');

fn main() -> Result<(), Box<dyn std::error::Error>> {
  let file = File::open("./1brc/measurements.txt")?;

  let data = mmap(&file)?;
  let mut current_line_starts_at = 0;

  /*
    We initially used a BTreeMap. And, though insertions ensured alphabetical ordering, it lead
    to a lot of string comparisons, costing us around 40% of the runtime.

    Preallocating the HashMap barely makes a runtime difference of 1s.

    Also, notice that we use Vec<u8> instead of String for the key. This saves us from UTF8
    parsing, decreasing the runtime by ~25s.
    Now, splitting by a character, like we're doing :

                      .split_once(|character| *character == b';'))

    is fine, inspite of UTF8 being a multivariable byte-length encoding. Because, for any multi
    byte-length UTF8 character, each byte has its upper bit set to 1. So, none of those bytes are
    ASCII characters. Or in other words, an ASCII character (like ';' or '\n') is never part of a
    multi byte-length UTF8 character.

    NOTE : Using &[u8] instead of Vec<u8> breaks the sequential read advice we gave to the Kernel.
  */
  let mut stats: HashMap<Vec<u8>, (i16, i64, usize, i16)> = HashMap::with_capacity(10_000);

  loop {
    let line = next_line(data, current_line_starts_at);
    match line.is_empty() {
      // We have read all the data.
      true => break,

      // Otherwise, update the value of current_line_starts_at, for the next iteration.
      _ => current_line_starts_at += line.len() + 1
    }

    // Instead of using split_once( ),
    // we leverage the fact that the semicolon must be at position 3 - 5, from backwards.
    // This decrements the runtime by ~5s.
    let mut semicolon_position = 0;
    for i in [5, 4, 3] {
      let j = (line.len() - 1) - i;

      if line[j] == b';' {
        semicolon_position = j;
      }
    }

    let station = &line[..semicolon_position];
    let temperature = &line[(semicolon_position + 1)..];

    let temperature = parse_temperature(temperature);

    // We initially did just stats.entry(station.to_string()).or_default(). But the problem with
    // that is :
    // Suppose the entry already exists. The existing entry will be returned. And, that recently
    // allocated station.to_string() will get dropped immediately, costing us an unnecessary
    // allocation.
    let entry = match stats.get_mut(station) {
      Some(entry) => entry,
      None => stats.entry(station.to_vec()).or_default()
    };

    entry.0 = entry.0.min(temperature);

    entry.1 += i64::from(temperature);
    entry.2 += 1;

    entry.3 = entry.3.max(temperature);
  }

  // Construct a BTreeMap from the HashMap.
  // This alphabetically sorts the keys.
  let mut stats = BTreeMap::from_iter(stats.into_iter().map(|(key, value)| {
    let key = unsafe { String::from_utf8_unchecked(key) };

    (key, value)
  }))
  .into_iter()
  .peekable();

  print!("{{");

  while let Some((station, (min, total, count, max))) = stats.next() {
    let mean = total / (count as i64);

    print!(
      "{station}={:1}/{:1}/{:1}",
      (min as f64) / 10.,
      (mean as f64) / 10.,
      (max as f64) / 10.
    );
    if stats.peek().is_some() {
      print!(",");
    }
  }

  println!("}}");

  Ok(())
}

fn mmap<'file>(file: &'_ File) -> Result<&'file [u8], Box<dyn std::error::Error>> {
  let file_size = file.metadata()?.len() as usize;

  let memory_region = unsafe {
    // NOTE : mmap doesn't read the whole file into memory in one go, but rather in chunks.
    libc::mmap(
      null_mut(),
      file_size,
      libc::PROT_READ,
      libc::MAP_SHARED,
      file.as_raw_fd(),
      0
    )
  };

  if memory_region == libc::MAP_FAILED {
    return Err("Failed mmapping input file".into());
  }

  /*
    We're advicing the Kernel, on how we'll read data from the memory region.
    Sequential reading indicates, the Kernel will :

      (1) load the file into memory, in large instead of small chunks.

      (2) free memory pages immediately after we read them

    etc.
  */
  if unsafe { madvise(memory_region, file_size, libc::MADV_SEQUENTIAL) } != 0 {
    return Err("Failed advising the Kernel about how we'll read the memory mapped file".into());
  }

  Ok(unsafe { std::slice::from_raw_parts(memory_region as *const u8, file_size) })
}

fn next_line(data: &[u8], starts_at: usize) -> &[u8] {
  let unread_data = &data[starts_at..];

  // Instead of split_first( ), we use memchr( ), which uses SIMD optimizations.
  // Though I personally didn't get any runtime decrement from this.
  let ends_at = unsafe {
    memchr(
      unread_data.as_ptr() as *const c_void,
      b'\n' as c_int,
      unread_data.len()
    )
  };

  match ends_at.is_null() {
    true => &[],

    _ => {
      let line_length =
        unsafe { ends_at.offset_from(unread_data.as_ptr() as *const c_void) } as usize;

      &unread_data[..line_length]
    }
  }
}

// Splits the given line at the semicolon character.
// The station name and unparsed temperature are returned.
// NOTE : This seems to slow down the code, eating ~20% of the runtime. Maybe because I don't have
//        big enough registers to do the SIMD operation effectively.
fn split_line(line: &[u8]) -> (&[u8], &[u8]) {
  // Again, instead of split_first( ), we implement a SIMD optimization.
  // Here, we have assumed that the line length <= 64 characters.
  let semicolon_position = unsafe {
    SEMICOLONS
      .simd_eq(u8x64::load_or_default(line))
      .first_set()
      .unwrap_unchecked()
  };

  let station = &line[..semicolon_position];
  let temperature = &line[(semicolon_position + 1)..];

  (station, temperature)
}

/*
  We were spending ~25% of the runtime, doing :

        let temperature: f64 = unsafe { str::from_utf8_unchecked(temperature) }.parse()?

  This function, leveraging the fact that each floating point number has only 1 decimal place,
  decremented that to ~7%.

  Suppose the fraction is 'x.y' or '-x.y'. We parse it as an i64. So, we'll return 'xy' or '-xy' as
  the parse result. When printing, you just divide that by 10.
*/
fn parse_temperature(input: &[u8]) -> i16 {
  let mut parsed: i16 = 0;
  let mut multiplier = 1;

  for character in input.iter().rev() {
    match character {
      b'.' => continue,

      b'-' => {
        parsed = -parsed;
        break;
      }

      _ => {
        let digit = character - b'0';
        parsed = (digit * multiplier) as i16 + parsed;

        multiplier *= 10;
      }
    }
  }

  parsed
}
