# Autonogrammer Project Structure

## Root Directory
```
aicompanion/
├── agents/                    # Python/DSpy agents
│   ├── code_generator.py      # Code generation with RPQE
│   └── test_engineer.py      # Test generation (entangled)
├── rust_backend_core/         # Rust backend (RPQE engines)
├── phoenix_app/              # Elixir/Phoenix orchestration
├── nomad/                   # Nomad job specifications
│   └── jobs/
│       ├── code_generator.nomad
│       └── test_engineer.nomad
├── terraform/                # Infrastructure as Code
├── deep-specs/              # Deep technical specifications
│   ├── AUTONOGRAMMER_BLUEPRINT.md
│   ├── CODE_QUALITY_BEST_PRACTICES.md
│   ├── RUST_BACKEND_CORE.md
│   ├── PYTHON_DSPY_UVX.md
│   ├── PHOENIX_ORCHESTRATION.md
│   ├── HASHICORP_NOMAD_CLUSTER.md
│   ├── AIC_FRAMEWORK.md
│   ├── WEB3_CRYPTO_STACK.md
│   ├── MULTICLOUD_INFRASTRUCTURE.md
│   ├── VOICE_COMMUNICATION_FRAMEWORK.md
│   ├── PURE_FUNCTIONED_CHAOS_SEQUENCES.md
│   └── WASM_WASMEDGE_MODULE.md
├── agents/                   # Agent implementations
├── tests/                   # Test suites
├── Dockerfile
├── docker-compose.yml
├── pyproject.toml           # Python project config
├── Cargo.toml              # Rust project config
├── mix.exs                 # Elixir project config
├── .gitignore
├── .editorconfig
├── .dockerignore
├── LICENSE                 # AGPL-3.0
├── CITATIONS.cff           # Citation metadata
├── README.md
├── CHANGELOG.md
├── CONTRIBUTING.md
├── SECURITY.md
├── AUTHORS.md
└── SHORT_COMMUNICATION.md  # Academic paper abstract
```

## Component Responsibilities

| Directory | Language | Purpose |
|-----------|----------|---------|
| `agents/` | Python | DSpy AI agents with RPQE |
| `rust_backend_core/` | Rust | Performance-critical RPQE engines |
| `phoenix_app/` | Elixir | Swarm orchestration and real-time channels |
| `nomad/jobs/` | HCL | Job scheduling for agents |
| `deep-specs/` | Markdown | Technical documentation |
| `terraform/` | HCL | Infrastructure provisioning |
| `tests/` | Multi | Test suites for all components |

## Entry Points

| Service | Port | Entry Point |
|---------|------|-------------|
| Phoenix Web | 4000 | `phx.server` |
| Code Generator Agent | 8080 | `agents/code_generator.py` |
| Test Engineer Agent | 8081 | `agents/test_engineer.py` |
| Coherence Guardian API | 5000 | Rust backend |
