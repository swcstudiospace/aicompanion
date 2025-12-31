# Autonogrammer AI Companion

Full-stack autonomous programming with RPQE architecture and multi-planetary grade resilience.

![License: AGPL-3.0](https://img.shields.io/badge/License-AGPL--3.0-blue.svg)
![Python 3.12](https://img.shields.io/badge/python-3.12-blue.svg)
![Rust 1.70](https://img.shields.io/badge/rust-1.70-orange.svg)
![Elixir 1.15](https://img.shields.io/badge/elixir-1.15-purple.svg)

## Quick Start

```bash
# Install dependencies
npm install
pip install -e ".[dev]"

# Build documentation
npm run build

# Serve documentation
npm run serve

# Run Phoenix API
cd phoenix_app && mix phx.server
```

## System Overview

Autonogrammer is a production-ready AI companion system leveraging Recursively Photonic Quantum Engineering (RPQE) principles and multi-planetary grade resilience patterns.

### Architecture

```
┌─────────────────────────────────────────────────────────┐
│                  Autonogrammer Full Stack                │
├─────────────────────────────────────────────────────────┤
│                                                                 │
│  ┌──────────┐  ┌──────────┐  ┌──────────┐           │
│  │  Rust    │  │  Python   │  │ Elixir   │           │
│  │  Core    │  │ DSpy     │  │ Phoenix  │           │
│  └──────────┘  └──────────┘  └──────────┘           │
│       │             │              │                      │
│       └─────────────┼──────────────┘                      │
│                     │                                     │
│              ┌─────▼──────┐                             │
│              │ Nomad       │                             │
│              │ Scheduler   │                             │
│              └─────────────┘                             │
└─────────────────────────────────────────────────────────┘
```

### Components

| Component | Technology | Purpose | Status |
|-----------|-----------|--------|---------|
| **Backend Core** | Rust 1.70 | RPQE + Quantum Resilience | ⚠️ Known Issue |
| **Agents** | Python 3.12 | DSpy autonomous agents | ✅ Working |
| **API Gateway** | Elixir 1.15 | Phoenix LiveView + JSON API | ✅ Working |
| **Orchestration** | Nomad | Multi-planetary scheduling | ✅ Defined |
| **Infrastructure** | Docker Compose | Containerized deployment | ✅ Configured |

### AutoQC Framework

All 10 programming best practices are formally enforced:

1. Descriptive Naming Convention
2. Magic Number Elimination
3. Boundary Input Validation
4. Intent-Based Documentation
5. Graceful Edge Case Handling
6. Dead Code Elimination
7. Early Return Pattern
8. Function Decomposition
9. Conventional Commit Messages
10. Critical Path Testing

### Quantum Engineering

- **Photonic Coherence Preservation (PCP)** - 96.5% target coherence
- **Recursive Quantum Superposition (RQS)** - 5 parallel strategy branches
- **Entanglement-Based Swarm Synchronization (EBSS)** - <1ms entanglement latency
- **Photonic Neural Feedback Loops (PNFL)** - 3 feedback levels
- **Quantum Gate Recursion (QGR)** - H, CNOT, X, Measure operations

### Multi-Planetary Grade

- **Quantum Tunneling** - Exponential backoff with quantum jitter
- **Circuit Breaker** - Measurement collapse pattern
- **Latency-Aware Routing** - Optimize based on region latency
- **Automatic Failover** - Circuit-based region switching
- **Coherence Monitoring** - 95%+ coherence target tracking
- **Quantum Annealing** - Adaptive optimization with temperature cooling

### Algebraic Testing Framework

Advanced mathematical algorithms for optimal test generation:

1. **Number Theory** - Perfect squares, GCD, LCM, Fibonacci sequences
2. **Euclidean Geometry** - N-dimensional distance, dot products, vector magnitudes
3. **Trigonometry** - Law of Cosines, entanglement angles, Heron's formula
4. **Linear Algebra** - Gram-Schmidt orthogonalization, vector projections
5. **Complex Analysis** - Euler's identity, complex phase cycles
6. **Harmonic Analysis** - Harmonic means, convergence analysis
7. **Optimization** - Perfect Pythagorean triples, geometric minimization

### API Endpoints

#### `/api/v1/analyze`
Code quality analysis with AutoQC compliance enforcement.

#### `/api/v1/health`
System health + RPQE metrics (coherence, entanglement, superposition).

#### `/api/v1/math/*`
Algebraic and Pythagorean analysis endpoints:
- `/api/v1/math/perfect_triples` - Primitive Pythagorean triples
- `/api/v1/math/fibonacci_sequence` - Fibonacci sequences
- `/api/v1/math/euclidean_distance` - N-dimensional distance
- `/api/v1/math/orthogonality_check` - Test independence
- `/api/v1/math/entanglement_angle` - Component coupling
- `/api/v1/math/coverage_area` - Heron's formula

### Development Setup

```bash
# Python agents
python3 -m venv .venv
source .venv/bin/activate
pip install -e ".[dev]"

# Phoenix API
cd phoenix_app
mix deps.get
mix phx.server

# Build documentation
npm run build
```

### Docker Deployment

```bash
# Start all services
docker-compose up -d

# Check status
docker-compose ps

# View logs
docker-compose logs -f
```

## Documentation

- [AUTONOGRAMMER_BLUEPRINT.md](deep-specs/AUTONOGRAMMER_BLUEPRINT.md) - Complete system blueprint
- [CODE_QUALITY_BEST_PRACTICES.md](deep-specs/CODE_QUALITY_BEST_PRACTICES.md) - AutoQC framework
- [SHOWCASE_STATUS.md](SHOWCASE_STATUS.md) - Implementation status
- [DEEP_SPECS/](deep-specs/) - Technical specifications

## License

Copyright (C) 2006-2024 SWCStudio

Licensed under GNU Affero General Public License v3.0 (AGPL-3.0)

[SPDX-License-Identifier: AGPL-3.0](https://spdx.org/licenses/AGPL-3.0.html)
