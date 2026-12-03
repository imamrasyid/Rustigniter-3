#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CiTestResult {
    pub name: String,
    pub passed: bool,
    pub message: String,
}

#[derive(Clone, Debug, Default)]
pub struct CiUnitTest {
    results: Vec<CiTestResult>,
}

impl CiUnitTest {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn results(&self) -> &[CiTestResult] {
        &self.results
    }
    pub fn run(
        &mut self,
        name: impl Into<String>,
        passed: bool,
        message: impl Into<String>,
    ) -> bool {
        let result = CiTestResult {
            name: name.into(),
            passed,
            message: message.into(),
        };
        let passed = result.passed;
        self.results.push(result);
        passed
    }
    pub fn assert_true(&mut self, name: impl Into<String>, condition: bool) -> bool {
        self.run(
            name,
            condition,
            if condition { "true" } else { "expected true" },
        )
    }
    pub fn assert_equal<T: PartialEq + std::fmt::Debug>(
        &mut self,
        name: impl Into<String>,
        expected: &T,
        actual: &T,
    ) -> bool {
        self.run(
            name,
            expected == actual,
            format!("expected {expected:?}, got {actual:?}"),
        )
    }
    pub fn assert_contains(
        &mut self,
        name: impl Into<String>,
        haystack: &str,
        needle: &str,
    ) -> bool {
        self.run(
            name,
            haystack.contains(needle),
            format!("expected {haystack:?} to contain {needle:?}"),
        )
    }
    pub fn passed(&self) -> usize {
        self.results.iter().filter(|result| result.passed).count()
    }
    pub fn failed(&self) -> usize {
        self.results.len() - self.passed()
    }
    pub fn report(&self) -> String {
        self.results
            .iter()
            .map(|result| {
                format!(
                    "{}: {} - {}",
                    if result.passed { "ok" } else { "FAIL" },
                    result.name,
                    result.message
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn records_assertions_and_report() {
        let mut test = CiUnitTest::new();
        assert!(test.assert_true("truth", true));
        assert!(!test.assert_contains("missing", "hello", "x"));
        assert_eq!((test.passed(), test.failed()), (1, 1));
        assert!(test.report().contains("FAIL: missing"));
    }
}
