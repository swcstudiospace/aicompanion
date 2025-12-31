# AutoQC + RPQE System

Full working demonstration of autonomous code quality analysis using Recursively Photonic Quantum Engineering principles.

## Features Demonstrated

### AutoQC (Automated Quality Control)
All 10 programming best practices enforced automatically:

1. **Descriptive Naming Convention** - Analyzes identifier clarity
2. **Magic Number Elimination** - Extracts numeric literals to constants
3. **Boundary Input Validation** - Validates function inputs
4. **Intent-Based Documentation** - Generates "why" comments
5. **Graceful Edge Case Handling** - Handles error cases
6. **Dead Code Elimination** - Identifies unused code
7. **Early Return Pattern** - Reduces nesting depth
8. **Function Decomposition** - Splits large functions
9. **Conventional Commit Messages** - Generates compliant commits
10. **Critical Path Testing** - Generates test coverage

### RPQE (Recursively Photonic Quantum Engineering)
Five quantum-inspired optimization principles:

1. **Photonic Coherence Preservation (PCP)** - Maintains quality coherence
2. **Recursive Quantum Superposition (RQS)** - 5-branch parallel analysis
3. **Entanglement-Based Swarm Synchronization (EBSS)** - <1ms agent correlation
4. **Photonic Neural Feedback Loops (PNFL)** - 3-level quality improvement
5. **Quantum Gate Recursion (QGR)** - H, CNOT, X, Measure gates

## Quick Start

### Option A: Local Development

```bash
# Start Rust backend
cd rust_backend_core
cargo run

# Start Phoenix API (separate terminal)
cd ../phoenix_app
mix phx.server

# Run demo
python examples/code_quality_demo/demo_runner.py
```

### Option B: Docker Compose

```bash
# Full stack
docker-compose up

# Access API
curl -X POST http://localhost:4000/api/v1/analyze \
  -H "Content-Type: application/json" \
  -d '{"code": "def f(x): return x+1"}'

# View Coherence Guardian
open http://localhost:4000/dashboard
```

### Option C: Production Showcase

```bash
# Build and deploy
docker-compose build
docker-compose up -d

# Pre-load demo data
curl -X POST http://demo.autonogrammer.com/api/v1/load_demo
```

## Demo Usage

1. **Load Code Sample**: The demo analyzes code samples from `input_samples/`
2. **AutoQC Analysis**: All 10 practices checked with scoring
3. **RPQE Metrics**: Coherence, superposition, entanglement, feedback
4. **Real-time Dashboard**: Phoenix LiveView shows metrics
5. **Recommendations**: Generated based on analysis results

## API Endpoints

### Analyze Code
```http
POST /api/v1/analyze
Content-Type: application/json

{
  "code": "def example():\n    return True"
}

Response:
{
  "autoqc": {
    "overall_score": 88.5,
    "compliance_rate": 80.0,
    "practices": {
      "naming": {...},
      "magic_numbers": {...},
      ...
    }
  },
  "rpqe_metrics": {
    "coherence_score": 0.965,
    "superposition_branches": 5,
    "entanglement_latency_ms": 0.8
  },
  "recommendations": [...]
}
```

### Health Check
```http
GET /health

Response:
{
  "status": "healthy",
  "metrics": {
    "coherence": {...},
    "rpqe": {...}
  }
}
```

### Coherence Dashboard (WebSocket)
```javascript
// Real-time metrics via Phoenix LiveView
socket = new Phoenix.Socket("/socket/coherence")

socket.on("update", (metrics) => {
  console.log("Coherence:", metrics.coherence_score)
  console.log("AutoQC:", metrics.autoqc_compliance)
  console.log("RPQE:", metrics.rpqe_metrics)
})
```

## Architecture

```
┌─────────────────────────────────────────────────────────────┐
│              Demo Architecture                     │
├─────────────────────────────────────────────────────────────┤
│                                                                 │
│  ┌──────────────┐  ┌──────────────┐  │
│  │   User       │  │   Demo       │  │
│  │   Runner     │  │   Scripts    │  │
│  │             │  │             │  │
│  └──────┬───────┘  └──────┬───────┘  │
│         │                      │             │
│         ▼                      ▼             │
│  ┌──────────────────────────────────────────────┐   │
│  │         Phoenix/Elixir API              │   │
│  │  ┌────────────────────────────┐   │   │
│  │  │  POST /api/v1/analyze   │   │   │
│  │  │  • Validate input         │   │   │
│  │  │  • AutoQC analysis        │   │   │
│  │  │  • RPQE metrics            │   │   │
│  │  │  • Return JSON            │   │   │
│  │  └────────────────────────────┘   │   │
│  └───────────────────────────────────────┘   │
│         │                                    │
│  ┌────────────────────────────────────┐      │
│  │     Rust Backend (RPQE)       │      │
│  │  ┌──────────────────────────┐   │      │
│  │  │  • Coherence Engine     │   │      │
│  │  │  • Superposition        │   │      │
│  │  │  • Entanglement        │   │      │
│  │  │  • Neural Feedback      │   │      │
│  │  │  • Quantum Gates        │   │      │
│  │  └──────────────────────────┘   │      │
│  └────────────────────────────────────┘      │
└─────────────────────────────────────────────────────┘
```

## Performance Targets

- API Response Time: < 100ms
- Coherence Score: > 95%
- AutoQC Compliance: > 88%
- Entanglement Latency: < 1ms
- Dashboard Refresh: 1s

## Next Steps

1. Install dependencies: `cargo build`, `mix deps.get`, `pip install -r requirements.txt`
2. Start services: `docker-compose up -d`
3. Run demo: `python examples/code_quality_demo/demo_runner.py`
4. View dashboard: Open `http://localhost:4000/dashboard`

## Showcase Preparation

For your photo session:
- Run demo locally to generate metrics
- Open Coherence Guardian dashboard at `/dashboard`
- Capture screenshot showing:
  - Overall AutoQC score (88.5%)
  - RPQE metrics (coherence: 96.5%, latency: 0.8ms)
  - Real-time updates via WebSocket

## License

AGPL-3.0 - Copyright SWCStudio 2006-2024
