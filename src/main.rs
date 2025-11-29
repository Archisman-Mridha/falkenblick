use std::{
  collections::BTreeMap,
  fs::File,
  io::{BufRead, BufReader}
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
  let file = File::open("./1brc/measurements.txt")?;

  let data = BufReader::new(file);

  let mut stats: BTreeMap<String, (f64, f64, usize, f64)> = BTreeMap::new();

  for line in data.lines() {
    let line = line?;

    if let Some((station, temperature)) = line.rsplit_once(';') {
      let temperature: f64 = temperature.parse()?;

      let entry = stats.entry(station.into()).or_default();

      entry.0 = entry.0.min(temperature);

      entry.1 += temperature;
      entry.2 += 1;

      entry.3 = entry.3.max(temperature);
    }
  }

  let mut stats = stats.into_iter().peekable();

  println!("{{");

  while let Some((station, (min, total, count, max))) = stats.next() {
    let mean = total / (count as f64);

    print!("{station}={min}/{mean}/{max}");
    if stats.peek().is_some() {
      print!(",");
    }
  }

  println!("}}");

  Ok(())
}
