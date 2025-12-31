# Contributing to Autonogrammer

Thank you for your interest in contributing to Autonogrammer! This document provides guidelines for contributing to the project.

## Code of Conduct

- Be respectful and inclusive
- Focus on what is best for the community
- Constructive criticism is welcome

## Getting Started

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (see [Conventional Commits](deep-specs/CODE_QUALITY_BEST_PRACTICES.md#9-conventional-commit-messages))
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

## Development Workflow

### Branch Structure
- `main` - Production-ready code
- `develop` - Integration branch for features
- `feature/*` - Feature branches
- `bugfix/*` - Bug fix branches
- `hotfix/*` - Critical fixes for production

### AutoQC Standards

All code must comply with [AutoQC Best Practices](deep-specs/CODE_QUALITY_BEST_PRACTICES.md):

1. Descriptive naming conventions
2. Magic number elimination
3. Boundary input validation
4. Intent-based documentation
5. Graceful edge case handling
6. Dead code elimination
7. Early return patterns
8. Function decomposition
9. Conventional commit messages
10. Critical path testing

### Code Style

#### Python
- Use Ruff for linting (`ruff check`)
- Use Black for formatting (`black .`)
- Run mypy for type checking (`mypy .`)
- Test coverage must exceed 80%

#### Rust
- Use `cargo fmt` for formatting
- Use `cargo clippy` for linting
- All tests must pass (`cargo test`)
- Document public APIs

#### Elixir
- Use `mix format` for formatting
- Use `mix credo` for linting
- Use `mix dialyzer` for type checking
- Test coverage must exceed 80%

## Testing

```bash
# Python tests
pytest --cov=agents --cov-report=html

# Rust tests
cargo test --all

# Elixir tests
mix test
```

## Pull Request Process

1. Ensure your PR description clearly describes the problem and solution
2. Update relevant documentation
3. Add tests for new features
4. Ensure all CI checks pass
5. Request review from maintainers

## License

By contributing, you agree that your contributions will be licensed under the AGPL-3.0 license.
