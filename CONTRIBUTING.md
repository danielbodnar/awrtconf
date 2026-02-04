# Contributing to awrtconf

Thank you for your interest in contributing to awrtconf! This document provides guidelines and instructions for contributing.

## Table of Contents

- [Code of Conduct](#code-of-conduct)
- [Getting Started](#getting-started)
- [Development Setup](#development-setup)
- [Making Changes](#making-changes)
- [Coding Standards](#coding-standards)
- [Testing](#testing)
- [Submitting Changes](#submitting-changes)
- [Reporting Issues](#reporting-issues)

## Code of Conduct

This project adheres to a code of conduct that all contributors are expected to follow. Please be respectful, inclusive, and considerate in all interactions.

## Getting Started

1. **Fork the repository** on GitHub
2. **Clone your fork** locally:
   ```bash
   git clone https://github.com/YOUR_USERNAME/Asuswrt-Configs-Deobfuscator.git
   cd Asuswrt-Configs-Deobfuscator
   ```
3. **Add the upstream remote**:
   ```bash
   git remote add upstream https://github.com/BigNerd95/Asuswrt-Configs-Deobfuscator.git
   ```

## Development Setup

### Prerequisites

- **Rust** 1.70 or later (install via [rustup](https://rustup.rs/))
- **Git** for version control

### Building

```bash
# Debug build
cargo build

# Release build
cargo build --release

# Run the tool
cargo run -- --help
```

### Running Tests

```bash
# Run all tests
cargo test

# Run tests with output
cargo test -- --nocapture

# Run a specific test
cargo test test_name
```

### Code Formatting

```bash
# Format code
cargo fmt

# Check formatting without making changes
cargo fmt -- --check
```

### Linting

```bash
# Run clippy lints
cargo clippy

# Run clippy with all targets
cargo clippy --all-targets --all-features
```

## Making Changes

### Branching Strategy

1. Create a new branch for your feature or fix:
   ```bash
   git checkout -b feature/your-feature-name
   # or
   git checkout -b fix/your-bug-fix
   ```

2. Keep your branch up to date with upstream:
   ```bash
   git fetch upstream
   git rebase upstream/master
   ```

### Commit Guidelines

We follow conventional commit messages:

```
<type>(<scope>): <description>

[optional body]

[optional footer]
```

**Types:**
- `feat`: New feature
- `fix`: Bug fix
- `docs`: Documentation changes
- `style`: Code style changes (formatting, etc.)
- `refactor`: Code refactoring
- `test`: Adding or updating tests
- `chore`: Maintenance tasks

**Examples:**
```
feat(cli): add --verbose flag for detailed output
fix(parser): handle malformed headers gracefully
docs(readme): add installation instructions for Windows
```

## Coding Standards

### Rust Style

- Follow the [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/)
- Use `rustfmt` for formatting (default configuration)
- Address all `clippy` warnings
- Write documentation comments for public APIs

### Code Organization

```
src/
├── main.rs          # Entry point and CLI definition
├── lib.rs           # Library interface (if applicable)
├── header.rs        # Header parsing/creation
├── obfuscation.rs   # Obfuscation algorithms
└── config.rs        # JSON config handling
```

### Error Handling

- Use `anyhow::Result` for application errors
- Provide meaningful error messages
- Include context with `.context()` or `.with_context()`

```rust
// Good
File::open(&path)
    .with_context(|| format!("Failed to open config file: {}", path.display()))?;

// Avoid
File::open(&path)?;  // No context
```

### Documentation

- Document all public functions, structs, and modules
- Include examples in documentation where helpful
- Keep comments concise and meaningful

```rust
/// Parses an 8-byte header from a config file.
///
/// # Arguments
///
/// * `header_data` - A slice containing exactly 8 bytes of header data
///
/// # Returns
///
/// Returns a `HeaderInfo` struct on success, or an error if the header
/// is invalid or uses an unknown profile.
///
/// # Example
///
/// ```
/// let header = parse_header(&data[..8])?;
/// println!("Profile: {}", header.profile);
/// ```
pub fn parse_header(header_data: &[u8]) -> Result<HeaderInfo> {
    // ...
}
```

## Testing

### Test Structure

- Unit tests go in the same file as the code they test
- Integration tests go in the `tests/` directory
- Test data files go in `tests/fixtures/`

### Writing Tests

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_deobfuscate_with_zero_randkey() {
        let input = vec![0xFF, 0xFE, 0xFD];
        let result = deobfuscate_body(&input, 0);
        assert_eq!(result, vec![0x00, 0x00, 0x00]);
    }

    #[test]
    fn test_roundtrip_obfuscation() {
        let original = b"test=value\0";
        let obfuscated = obfuscate_body(original, 0);
        let deobfuscated = deobfuscate_body(&obfuscated, 0);
        // Note: NULL bytes may not roundtrip exactly due to algorithm limitations
        assert!(deobfuscated.windows(4).any(|w| w == b"test"));
    }
}
```

### Test Coverage

We aim for high test coverage on:
- Header parsing edge cases
- Obfuscation/deobfuscation algorithms
- JSON serialization/deserialization
- CLI argument parsing
- Error conditions

## Submitting Changes

### Pull Request Process

1. **Ensure your code passes all checks:**
   ```bash
   cargo fmt -- --check
   cargo clippy --all-targets
   cargo test
   ```

2. **Update documentation** if you've changed functionality

3. **Push your branch** to your fork:
   ```bash
   git push origin feature/your-feature-name
   ```

4. **Create a Pull Request** on GitHub with:
   - Clear title describing the change
   - Description of what and why
   - Reference to any related issues

### Pull Request Checklist

- [ ] Code compiles without warnings
- [ ] All tests pass
- [ ] Code is formatted with `rustfmt`
- [ ] No `clippy` warnings
- [ ] Documentation updated (if applicable)
- [ ] Commit messages follow guidelines
- [ ] PR description explains the changes

### Review Process

1. Maintainers will review your PR
2. Address any feedback or requested changes
3. Once approved, your PR will be merged

## Reporting Issues

### Bug Reports

When reporting bugs, please include:

- **awrtconf version** (`awrtconf --version`)
- **Operating system** and version
- **Steps to reproduce** the issue
- **Expected behavior** vs actual behavior
- **Config file sample** (if applicable, with sensitive data removed)

### Feature Requests

For feature requests, please describe:

- **Use case**: What problem would this solve?
- **Proposed solution**: How should it work?
- **Alternatives considered**: Other approaches you've thought of

### Security Issues

For security vulnerabilities, please **do not** open a public issue. Instead, contact the maintainers directly.

## Questions?

If you have questions about contributing, feel free to:

- Open a [Discussion](https://github.com/BigNerd95/Asuswrt-Configs-Deobfuscator/discussions) on GitHub
- Ask in an issue (label it as `question`)

---

Thank you for contributing to awrtconf!
