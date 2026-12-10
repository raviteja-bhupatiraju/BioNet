//! Minimal numeric CSV: one header row, comma separated, every cell a number (`nan`, `inf` allowed).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Csv {
    pub header: Vec<String>,
    pub rows: Vec<Vec<f64>>,
}

impl Csv {
    /// Blank lines and lines starting with `#` are skipped.
    pub fn parse(s: &str) -> Result<Csv, String> {
        let mut lines = s.lines().map(str::trim).enumerate().filter(|(_, l)| !l.is_empty() && !l.starts_with('#'));
        let (_, head) = lines.next().ok_or("empty CSV")?;
        let header: Vec<String> = head.split(',').map(|h| h.trim().to_string()).collect();
        let mut rows = Vec::new();
        for (i, l) in lines {
            let row = l
                .split(',')
                .map(|c| c.trim().parse::<f64>().map_err(|_| format!("line {}: bad number {c:?}", i + 1)))
                .collect::<Result<Vec<f64>, String>>()?;
            if row.len() != header.len() {
                return Err(format!("line {}: {} cells, header has {}", i + 1, row.len(), header.len()));
            }
            rows.push(row);
        }
        Ok(Csv { header, rows })
    }

    pub fn column_index(&self, name: &str) -> Option<usize> {
        self.header.iter().position(|h| h == name)
    }

    pub fn column(&self, name: &str) -> Option<Vec<f64>> {
        self.column_index(name).map(|i| self.col(i))
    }

    pub fn col(&self, i: usize) -> Vec<f64> {
        self.rows.iter().map(|r| r[i]).collect()
    }

    /// Shortest round-trip formatting.
    pub fn to_csv_string(&self) -> String {
        let mut s = self.header.join(",");
        s.push('\n');
        for r in &self.rows {
            s.push_str(&r.iter().map(|v| format!("{v:?}")).collect::<Vec<_>>().join(","));
            s.push('\n');
        }
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let c = Csv::parse("# comment\nt_ms,v\n0.0,-65\n0.02,-64.5\n").unwrap();
        assert_eq!(c.header, vec!["t_ms", "v"]);
        assert_eq!(c.column("v").unwrap(), vec![-65.0, -64.5]);
        assert_eq!(Csv::parse(&c.to_csv_string()).unwrap(), c);
        assert!(Csv::parse("a,b\n1\n").is_err());
        assert!(Csv::parse("a\nx\n").is_err());
    }
}
