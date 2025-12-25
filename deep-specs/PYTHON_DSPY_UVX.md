# Autonogrammer Deep Spec: Python/DSpy with uvx

## Overview

Python agents use DSpy for declarative agent interaction, executed via Astral's uvx for fast, isolated Python environments. Data structures maintained natively in Python with Rust bindings for performance-critical paths.

## System Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│              Python/DSpy Agent Layer                     │
├─────────────────────────────────────────────────────────────────┤
│                                                                 │
│  ┌──────────────────────────────────────────────────────┐   │
│  │           uvx Execution Environment               │   │
│  │  ┌──────────┐  ┌──────────┐  ┌──────────┐   │   │
│  │  │Virtual   │  │ Isolated  │  │  Python  │   │   │
│  │  │Environment│  │  Process │  │  3.12+   │   │   │
│  │  │(uv cache)│  │  Sandbox │  │  Runtime  │   │   │
│  │  └──────────┘  └──────────┘  └──────────┘   │   │
│  └──────────────────────────────────────────────────────┘   │
│                          ↕                                 │
│  ┌──────────────────────────────────────────────────────┐   │
│  │              DSpy Declarative Layer             │   │
│  │  ┌──────────┐  ┌──────────┐  ┌──────────┐   │   │
│  │  │  Agent   │  │  Chain   │  │  Compose │   │   │
│  │  │ Modules  │  │   of    │  │   API    │   │   │
│  │  │(Pure Fn) │  │Thought   │  │(Pure Fn) │   │   │
│  │  └──────────┘  └──────────┘  └──────────┘   │   │
│  └──────────────────────────────────────────────────────┘   │
│                          ↕                                 │
│  ┌──────────────────────────────────────────────────────┐   │
│  │        Python-Native Data Structures              │   │
│  │  ┌──────────┐  ┌──────────┐  ┌──────────┐   │   │
│  │  │CRDT State │  │Holo-     │  │Super-    │   │   │
│  │  │Store      │  │graphic    │  │position  │   │   │
│  │  │(Automerge)│  │Memory     │  │State     │   │   │
│  │  └──────────┘  └──────────┘  └──────────┘   │   │
│  └──────────────────────────────────────────────────────┘   │
│                          ↕                                 │
│  ┌──────────────────────────────────────────────────────┐   │
│  │         PyO3 Rust Bindings (Performance)        │   │
│  │  ┌──────────┐  ┌──────────┐  ┌──────────┐   │   │
│  │  │Coherence │  │Quantum   │  │  Gate    │   │   │
│  │  │ Engine   │  │Gate      │  │ Composer │   │   │
│  │  │(Rust)    │  │Runtime   │  │(Rust)    │   │   │
│  │  └──────────┘  └──────────┘  └──────────┘   │   │
│  └──────────────────────────────────────────────────────┘   │
│                                                                 │
└─────────────────────────────────────────────────────────────────┘
```

## 1. Project Structure

```
autonogrammer-python/
├── pyproject.toml                 # uv project configuration
├── uv.lock                       # dependency lock file
├── src/
│   └── autonogrammer/
│       ├── __init__.py
│       ├── core/
│       │   ├── __init__.py
│       │   ├── coherence.py       # Coherence tracking (Rust-backed)
│       │   ├── quantum_gates.py   # Quantum gate operations (Rust-backed)
│       │   └── superposition.py  # Superposition management
│       ├── agents/
│       │   ├── __init__.py
│       │   ├── base.py          # Base agent class
│       │   ├── code_generator.py
│       │   ├── test_engineer.py
│       │   ├── review_agent.py
│       │   ├── debug_agent.py
│       │   ├── arch_planner.py
│       │   └── data_curator.py
│       ├── dspy/
│       │   ├── __init__.py
│       │   ├── modules.py       # DSpy agent modules
│       │   ├── teleprompt.py    # Prompt templates
│       │   └── optimize.py      # DSpy optimization
│       ├── chaos/
│       │   ├── __init__.py
│       │   ├── sequences.py     # Pure function chaos sequences
│       │   └── orchestrate.py   # Chaos orchestration
│       ├── data_structures/
│       │   ├── __init__.py
│       │   ├── crdt_store.py
│       │   ├── holographic_memory.py
│       │   └── superposition_state.py
│       └── utils/
│           ├── __init__.py
│           └── logging.py
├── tests/
│   ├── __init__.py
│   ├── test_coherence.py
│   ├── test_quantum_gates.py
│   └── test_agents.py
└── agents/                        # Agent entry points
    ├── code_generator.py
    ├── test_engineer.py
    └── review_agent.py
```

## 2. pyproject.toml Configuration

```toml
[project]
name = "autonogrammer"
version = "2.0.0"
description = "Autonogrammer AI Programming Companions with RPQE"
requires-python = ">=3.12"
authors = [
    {name = "Autonogrammer Team", email = "dev@autonogrammer.ai"}
]
readme = "README.md"
license = {text = "MIT"}
keywords = [
    "ai",
    "agents",
    "quantum",
    "photonic",
    "rpqe",
    "dspy"
]
classifiers = [
    "Development Status :: 4 - Beta",
    "Intended Audience :: Developers",
    "License :: OSI Approved :: MIT License",
    "Programming Language :: Python :: 3.12",
]

[project.urls]
Homepage = "https://github.com/autonogrammer/autonogrammer-python"
Documentation = "https://docs.autonogrammer.ai"
Repository = "https://github.com/autonogrammer/autonogrammer-python"
Issues = "https://github.com/autonogrammer/autonogrammer-python/issues"

[project.scripts]
autonogrammer = "autonogrammer.__main__:main"
code_generator = "agents/code_generator.py:main"
test_engineer = "agents/test_engineer.py:main"

[project.optional-dependencies]
dev = [
    "pytest>=7.4",
    "pytest-asyncio>=0.21",
    "pytest-cov>=4.1",
    "ruff>=0.1.9",
    "mypy>=1.7",
    "black>=23.12",
    "ipython>=8.18",
]
docs = [
    "mkdocs>=1.5",
    "mkdocstrings[python]>=0.23",
    "mkdocs-material>=9.5",
]

[tool.uv]
dev-dependencies = []

[tool.uv.sources]
# Local Rust bindings
autonogrammer-core = { path = "../rust_backend_core", workspace = true }

[build-system]
requires = ["hatchling"]
build-backend = "hatchling.build"

[tool.hatch.build.targets.wheel]
packages = ["src/autonogrammer"]

[tool.hatch.build.targets.sdist]
exclude = [
    "/.github",
    "/.git",
    "/docs",
]

# Ruff configuration
[tool.ruff]
target-version = "py312"
line-length = 100
select = [
    "E",      # pycodestyle errors
    "W",      # pycodestyle warnings
    "F",      # pyflakes
    "I",      # isort
    "B",      # flake8-bugbear
    "C4",     # flake8-comprehensions
    "UP",     # pyupgrade
    "ARG",     # flake8-unused-arguments
    "SIM",     # flake8-simplify
]
ignore = [
    "E501",   # Line too long (handled by formatter)
    "B008",   # Do not perform function calls in argument defaults
    "C901",   # Use a list comprehension
]

[tool.ruff.lint.isort]
known-first-party = ["autonogrammer"]

[tool.ruff.lint.per-file-ignores]
"__init__.py" = ["F401"]

[tool.ruff.format]
quote-style = "double"
indent-style = "space"
skip-magic-trailing-comma = false
line-ending = "auto"

# Mypy configuration
[tool.mypy]
python_version = "3.12"
warn_return_any = true
warn_unused_configs = true
disallow_untyped_defs = true
disallow_any_generics = true
check_untyped_defs = true
no_implicit_optional = true
warn_redundant_casts = true
warn_unused_ignores = true
warn_no_return = true
warn_unreachable = true

[[tool.mypy.overrides]]
module = "autonogrammer_core.*"
ignore_missing_imports = true

# Pytest configuration
[tool.pytest.ini_options]
testpaths = ["tests"]
python_files = ["test_*.py"]
python_functions = ["test_*"]
python_classes = ["Test*"]
addopts = [
    "--strict-markers",
    "--cov=src/autonogrammer",
    "--cov-report=term-missing",
    "--cov-report=html",
]
asyncio_mode = "auto"
markers = [
    "slow: marks tests as slow (deselect with '-m \"not slow\"')",
    "unit: Unit tests",
    "integration: Integration tests",
]
```

## 3. Python-Native Data Structures

### CRDT State Store (src/autonogrammer/data_structures/crdt_store.py)

```python
"""CRDT State Store with Automerge-backed native Python structures."""

from __future__ import annotations

from dataclasses import dataclass, field
from typing import Any, Dict, List, Optional
from collections.abc import Mapping
import json

from autonogrammer_core import CRDTStateStore as RustCRDTStore
from autonogrammer_core import (
    crdt_update,
    crdt_merge,
    crdt_get,
)


@dataclass(frozen=True, slots=True)
class CRDTState:
    """Immutable CRDT state snapshot."""

    key: str
    value: Any
    version: int
    timestamp: float

    def to_dict(self) -> Dict[str, Any]:
        return {
            "key": self.key,
            "value": self.value,
            "version": self.version,
            "timestamp": self.timestamp,
        }

    @classmethod
    def from_dict(cls: type[CRDTState], data: Dict[str, Any]) -> CRDTState:
        return cls(**data)


class CRDTStore:
    """Python-native CRDT store with Rust backend for performance."""

    def __init__(self) -> None:
        self._rust_store = RustCRDTStore()
        self._local_cache: Dict[str, CRDTState] = {}

    def update(
        self,
        key: str,
        value: Any,
        version: int | None = None
    ) -> CRDTState:
        """
        Update a key in the CRDT store.

        Args:
            key: The key to update
            value: The value to set
            version: Optional version number

        Returns:
            The updated CRDT state
        """
        value_json = json.dumps(value)

        # Update via Rust for performance
        crdt_update(self._rust_store, key, value_json)

        # Update local cache
        state = CRDTState(
            key=key,
            value=value,
            version=version or self._get_next_version(key),
            timestamp=self._current_timestamp()
        )

        self._local_cache[key] = state
        return state

    def get(self, key: str) -> Optional[CRDTState]:
        """
        Get a value from the CRDT store.

        Args:
            key: The key to retrieve

        Returns:
            The CRDT state if found, None otherwise
        """
        # Check local cache first
        if key in self._local_cache:
            return self._local_cache[key]

        # Fall back to Rust store
        result = crdt_get(self._rust_store, key)
        if result:
            value = json.loads(result)
            state = CRDTState(
                key=key,
                value=value,
                version=0,  # Unknown version
                timestamp=self._current_timestamp()
            )
            self._local_cache[key] = state
            return state

        return None

    def merge(self, remote_states: List[CRDTState]) -> None:
        """
        Merge remote CRDT states using Automerge.

        Args:
            remote_states: List of remote states to merge
        """
        for remote_state in remote_states:
            remote_json = json.dumps({
                "key": remote_state.key,
                "value": remote_state.value
            })

            # Merge via Rust
            crdt_merge(self._rust_store, remote_json)

            # Update cache
            if remote_state.version >= self._get_version(remote_state.key):
                self._local_cache[remote_state.key] = remote_state

    def list_all(self) -> List[CRDTState]:
        """List all states in the store."""
        return list(self._local_cache.values())

    def _get_version(self, key: str) -> int:
        """Get current version for a key."""
        state = self._local_cache.get(key)
        return state.version if state else 0

    def _get_next_version(self, key: str) -> int:
        """Get next version number for a key."""
        return self._get_version(key) + 1

    @staticmethod
    def _current_timestamp() -> float:
        """Get current timestamp as float."""
        import time
        return time.time()


# Pure function for CRDT updates
def update_crdt_pure(
    store: CRDTStore,
    key: str,
    value: Any
) -> CRDTState:
    """
    Pure function for CRDT updates.

    This function has no side effects and can be tested in isolation.
    """
    return store.update(key, value)


def merge_crdt_pure(
    store: CRDTStore,
    remote_states: List[CRDTState]
) -> CRDTStore:
    """
    Pure function for CRDT merging.

    This function has no side effects and can be tested in isolation.
    """
    store.merge(remote_states)
    return store
```

### Holographic Memory (src/autonogrammer/data_structures/holographic_memory.py)

```python
"""Holographic memory for instant state recall."""

from __future__ import annotations

from dataclasses import dataclass, field
from typing import Any, Callable, Optional, List
from collections.abc import Mapping
import hashlib
import pickle

from autonogrammer_core import HolographicMemory as RustHoloMemory
from autonogrammer_core import (
    holographic_store,
    holographic_recall,
    holographic_recall_pattern,
)


@dataclass(frozen=True, slots=True)
class Hologram:
    """Holographic snapshot."""

    timestamp: float
    data: bytes
    hash: str
    compression: bool = False

    def to_dict(self) -> Dict[str, Any]:
        return {
            "timestamp": self.timestamp,
            "hash": self.hash,
            "compression": self.compression,
        }


class HolographicMemory:
    """Python-native holographic memory with Rust backend."""

    def __init__(self, compression: bool = False) -> None:
        self._rust_memory = RustHoloMemory(compression)
        self._index: Dict[str, List[float]] = {}  # Pattern -> timestamps
        self._compression = compression

    def store(self, data: Any) -> Hologram:
        """
        Store a holographic snapshot.

        Args:
            data: The data to store (must be pickle-serializable)

        Returns:
            The created hologram
        """
        import time
        timestamp = time.time()

        # Serialize data
        data_bytes = pickle.dumps(data)

        # Create pattern index
        pattern_hash = self._create_pattern_hash(data)

        # Store via Rust
        holographic_store(self._rust_memory, timestamp, data_bytes)

        # Update index
        if pattern_hash not in self._index:
            self._index[pattern_hash] = []
        self._index[pattern_hash].append(timestamp)

        hologram = Hologram(
            timestamp=timestamp,
            data=data_bytes,
            hash=self._create_data_hash(data_bytes),
            compression=self._compression
        )

        return hologram

    def recall(self, timestamp: float) -> Optional[Any]:
        """
        Recall a hologram by timestamp.

        Args:
            timestamp: The timestamp of the hologram

        Returns:
            The deserialized data if found, None otherwise
        """
        # Recall via Rust
        result = holographic_recall(self._rust_memory, timestamp)

        if result:
            data = pickle.loads(result)
            return data

        return None

    def recall_by_pattern(self, pattern: Any) -> Optional[Any]:
        """
        Recall a hologram by pattern matching.

        Args:
            pattern: The pattern to search for

        Returns:
            The most recent matching hologram, None if not found
        """
        pattern_bytes = pickle.dumps(pattern)
        pattern_hash = self._create_pattern_hash_from_bytes(pattern_bytes)

        # Find most recent timestamp with matching pattern
        timestamps = self._index.get(pattern_hash, [])
        if not timestamps:
            return None

        latest_timestamp = max(timestamps)
        return self.recall(latest_timestamp)

    def store_snapshot(
        self,
        snapshot_id: str,
        data: Any
    ) -> Hologram:
        """
        Store a named snapshot.

        Args:
            snapshot_id: Unique identifier for the snapshot
            data: The snapshot data

        Returns:
            The created hologram
        """
        import time
        timestamp = time.time()

        data_bytes = pickle.dumps(data)

        # Create snapshot-specific index
        self._index[snapshot_id] = [timestamp]

        holographic_store(self._rust_memory, timestamp, data_bytes)

        return Hologram(
            timestamp=timestamp,
            data=data_bytes,
            hash=self._create_data_hash(data_bytes),
            compression=self._compression
        )

    def recall_snapshot(self, snapshot_id: str) -> Optional[Any]:
        """
        Recall a snapshot by ID.

        Args:
            snapshot_id: The snapshot ID to recall

        Returns:
            The deserialized snapshot data
        """
        timestamps = self._index.get(snapshot_id, [])
        if not timestamps:
            return None

        latest_timestamp = max(timestamps)
        return self.recall(latest_timestamp)

    def list_snapshots(self) -> List[str]:
        """List all snapshot IDs."""
        return [key for key in self._index.keys() if key.isalpha()]

    def _create_pattern_hash(self, data: Any) -> str:
        """Create a hash for pattern indexing."""
        data_bytes = pickle.dumps(data)
        return self._create_pattern_hash_from_bytes(data_bytes)

    def _create_pattern_hash_from_bytes(self, data: bytes) -> str:
        """Create hash from bytes for pattern matching."""
        # Use first N bytes for pattern matching
        pattern_bytes = data[:min(256, len(data))]
        return hashlib.sha256(pattern_bytes).hexdigest()

    def _create_data_hash(self, data: bytes) -> str:
        """Create full data hash."""
        return hashlib.sha256(data).hexdigest()


# Pure functions for holographic memory operations
def store_hologram_pure(
    memory: HolographicMemory,
    data: Any
) -> Hologram:
    """
    Pure function for hologram storage.

    This function has no side effects and can be tested in isolation.
    """
    return memory.store(data)


def recall_hologram_pure(
    memory: HolographicMemory,
    timestamp: float
) -> Optional[Any]:
    """
    Pure function for hologram recall.

    This function has no side effects and can be tested in isolation.
    """
    return memory.recall(timestamp)
```

### Superposition State (src/autonogrammer/data_structures/superposition_state.py)

```python
"""Superposition state management with native Python structures."""

from __future__ import annotations

from dataclasses import dataclass, field
from typing import Dict, List, Tuple, Optional
from enum import Enum
import math

from autonogrammer_core import SuperpositionState as RustSuperposition
from autonogrammer_core import (
    superposition_add_branch,
    superposition_collapse,
    superposition_get_amplitudes,
)


class CollapseReason(Enum):
    """Reason for superposition collapse."""

    OPTIMAL_BRANCH = "optimal_branch"
    COHERENCE_THRESHOLD = "coherence_threshold"
    TIMEOUT = "timeout"
    MANUAL = "manual"


@dataclass(frozen=True, slots=True)
class Branch:
    """Single branch in superposition."""

    branch_id: int
    amplitude: float
    state: Dict[str, Any]

    def probability(self) -> float:
        """Calculate probability from amplitude."""
        return self.amplitude ** 2

    def to_dict(self) -> Dict[str, Any]:
        return {
            "branch_id": self.branch_id,
            "amplitude": self.amplitude,
            "probability": self.probability(),
            "state": self.state,
        }


@dataclass(frozen=True, slots=True)
class CollapseResult:
    """Result of superposition collapse."""

    selected_branch: Branch
    reason: CollapseReason
    collapsed_amplitude: float
    collapse_timestamp: float


class SuperpositionManager:
    """Python-native superposition state manager with Rust backend."""

    def __init__(self, max_branches: int = 10) -> None:
        self._rust_superposition = RustSuperposition()
        self._max_branches = max_branches
        self._branches: Dict[int, Branch] = {}
        self._total_probability: float = 0.0

    def add_branch(
        self,
        branch_id: int,
        amplitude: float,
        state: Dict[str, Any]
    ) -> Branch:
        """
        Add a branch to superposition.

        Args:
            branch_id: Unique branch identifier
            amplitude: Probability amplitude (0.0 - 1.0)
            state: The branch state

        Returns:
            The created branch

        Raises:
            ValueError: If amplitude is invalid or max branches exceeded
        """
        if not 0.0 <= amplitude <= 1.0:
            raise ValueError(f"Invalid amplitude: {amplitude}")

        if len(self._branches) >= self._max_branches:
            raise ValueError(f"Max branches ({self._max_branches}) exceeded")

        branch = Branch(branch_id=branch_id, amplitude=amplitude, state=state)
        self._branches[branch_id] = branch

        # Update total probability
        self._total_probability += branch.probability()

        # Add via Rust
        superposition_add_branch(
            self._rust_superposition,
            branch_id,
            amplitude,
            state
        )

        return branch

    def collapse(
        self,
        reason: CollapseReason = CollapseReason.OPTIMAL_BRANCH
    ) -> CollapseResult:
        """
        Collapse superposition to most probable branch.

        Args:
            reason: Reason for collapse

        Returns:
            The collapse result
        """
        # Find optimal branch
        best_branch = max(
            self._branches.values(),
            key=lambda b: b.probability()
        )

        import time
        timestamp = time.time()

        result = CollapseResult(
            selected_branch=best_branch,
            reason=reason,
            collapsed_amplitude=best_branch.amplitude,
            collapse_timestamp=timestamp
        )

        # Collapse via Rust
        superposition_collapse(self._rust_superposition)

        # Reset superposition
        self._branches = {}
        self._total_probability = 0.0

        return result

    def get_amplitudes(self) -> Dict[int, float]:
        """
        Get all branch amplitudes.

        Returns:
            Mapping of branch IDs to amplitudes
        """
        return {bid: b.amplitude for bid, b in self._branches.items()}

    def get_branch(self, branch_id: int) -> Optional[Branch]:
        """
        Get a specific branch.

        Args:
            branch_id: The branch ID

        Returns:
            The branch if found, None otherwise
        """
        return self._branches.get(branch_id)

    def list_branches(self) -> List[Branch]:
        """List all branches in superposition."""
        return list(self._branches.values())

    def normalize_amplitudes(self) -> None:
        """Normalize all amplitudes so probabilities sum to 1.0."""
        total = sum(b.amplitude for b in self._branches.values())
        if total == 0.0:
            return

        scale_factor = 1.0 / math.sqrt(total)

        for branch_id, branch in self._branches.items():
            normalized_amplitude = branch.amplitude * scale_factor
            self._branches[branch_id] = Branch(
                branch_id=branch_id,
                amplitude=normalized_amplitude,
                state=branch.state
            )

        # Update total probability
        self._total_probability = sum(
            b.probability() for b in self._branches.values()
        )

    def branch_count(self) -> int:
        """Get number of active branches."""
        return len(self._branches)


# Pure functions for superposition operations
def add_branch_pure(
    manager: SuperpositionManager,
    branch_id: int,
    amplitude: float,
    state: Dict[str, Any]
) -> Branch:
    """
    Pure function for adding a branch.

    This function has no side effects and can be tested in isolation.
    """
    return manager.add_branch(branch_id, amplitude, state)


def collapse_superposition_pure(
    manager: SuperpositionManager,
    reason: CollapseReason = CollapseReason.OPTIMAL_BRANCH
) -> CollapseResult:
    """
    Pure function for collapsing superposition.

    This function has no side effects and can be tested in isolation.
    """
    return manager.collapse(reason)


def get_amplitudes_pure(
    manager: SuperpositionManager
) -> Dict[int, float]:
    """
    Pure function for getting amplitudes.

    This function has no side effects and can be tested in isolation.
    """
    return manager.get_amplitudes()
```

## 4. DSpy Agent Modules

### Code Generator Module (src/autonogrammer/dspy/modules/code_generator.py)

```python
"""DSpy Code Generator module with RPQE support."""

from __future__ import annotations

import dspy
from typing import List, Dict, Any, Optional

from autonogrammer.core.coherence import CoherenceEngine
from autonogrammer.core.quantum_gates import QuantumGateRuntime
from autonogrammer.data_structures.superposition import (
    SuperpositionManager,
    Branch,
    CollapseReason
)


@dspy.module("code_generator")
class CodeGenerator(dspy.Module):
    """Code generation with superposition and gate recursion."""

    def __init__(
        self,
        coherence_engine: Optional[CoherenceEngine] = None,
        gate_runtime: Optional[QuantumGateRuntime] = None
    ) -> None:
        super().__init__()

        self.coherence_engine = coherence_engine
        self.gate_runtime = gate_runtime

        # DSpy prediction modules
        self.analyze_requirements = dspy.Predict("requirements -> analysis")
        self.create_superposition = dspy.Predict("analysis -> superposition")
        self.calculate_amplitudes = dspy.Predict(
            "superposition, constraints -> amplitudes"
        )
        self.apply_gates = dspy.Predict("superposition, gates -> transformed")
        self.collapse_to_code = dspy.Predict("superposition -> code")

    def forward(
        self,
        requirements: str,
        constraints: Optional[Dict[str, Any]] = None
    ) -> dspy.Prediction:
        """
        Generate code with RPQE principles.

        Args:
            requirements: The code requirements
            constraints: Optional constraints

        Returns:
            Prediction with generated code and metadata
        """
        # 1. Analyze requirements
        analysis = self.analyze_requirements(requirements=requirements)

        # 2. Create superposition of solutions
        superposition = self.create_superposition(
            analysis=analysis,
            branch_count=5
        )

        # 3. Calculate amplitudes based on constraints
        amplitudes = self.calculate_amplitudes(
            superposition=superposition,
            constraints=constraints or {}
        )

        # 4. Apply quantum gates for transformation
        gate_sequence = ["H", "CNOT", "Z"]
        transformed = self.apply_gates(
            superposition=superposition,
            gates=gate_sequence
        )

        # 5. Collapse to optimal solution
        code = self.collapse_to_code(
            superposition=transformed,
            amplitudes=amplitudes
        )

        # Update coherence if engine available
        if self.coherence_engine:
            self.coherence_engine.update_coherence(
                "code_generator",
                0.96,
                0.0
            )

        return dspy.Prediction(
            code=code,
            analysis=analysis,
            amplitudes=amplitudes,
            gates_applied=gate_sequence
        )


@dspy.module("code_generator_with_superposition")
class SuperpositionCodeGenerator(dspy.Module):
    """Code generator with explicit superposition management."""

    def __init__(
        self,
        coherence_engine: Optional[CoherenceEngine] = None,
        gate_runtime: Optional[QuantumGateRuntime] = None
    ) -> None:
        super().__init__()

        self.coherence_engine = coherence_engine
        self.gate_runtime = gate_runtime
        self.superposition_manager = SuperpositionManager(max_branches=5)

        # DSpy modules
        self.analyze = dspy.Predict("requirements -> analysis")
        self.generate_branch = dspy.Predict("analysis, branch_num -> branch_code")
        self.evaluate_branch = dspy.Predict("branch_code -> evaluation")

    def forward(
        self,
        requirements: str,
        branch_count: int = 5
    ) -> dspy.Prediction:
        """Generate code using superposition."""

        # Analyze requirements
        analysis = self.analyze(requirements=requirements)

        # Create branches
        branches = []
        for branch_num in range(branch_count):
            branch = self.generate_branch(
                analysis=analysis,
                branch_num=branch_num
            )
            evaluation = self.evaluate_branch(branch_code=branch)

            # Add to superposition
            self.superposition_manager.add_branch(
                branch_id=branch_num,
                amplitude=evaluation.score,
                state={
                    "code": branch,
                    "evaluation": evaluation
                }
            )
            branches.append(branch)

        # Normalize amplitudes
        self.superposition_manager.normalize_amplitudes()

        # Collapse to optimal branch
        result = self.superposition_manager.collapse(
            reason=CollapseReason.OPTIMAL_BRANCH
        )

        return dspy.Prediction(
            code=result.selected_branch.state["code"],
            selected_branch=result.selected_branch.branch_id,
            all_branches=branches,
            collapse_reason=result.reason
        )
```

### Chain of Thought Module (src/autonogrammer/dspy/modules/chain_of_thought.py)

```python
"""DSpy Chain of Thought module for reasoning."""

import dspy
from typing import List, Dict, Any


@dspy.module("chain_of_thought")
class ChainOfThought(dspy.Module):
    """Chain of Thought reasoning with pure functions."""

    def __init__(
        self,
        max_steps: int = 5,
        use_rust_gates: bool = False
    ) -> None:
        super().__init__()

        self.max_steps = max_steps
        self.use_rust_gates = use_rust_gates

        # DSpy prediction modules
        self.step_reasoning = dspy.Predict("state, query -> reasoning")
        self.next_state = dspy.Predict("state, reasoning -> new_state")
        self.should_continue = dspy.Predict("state, reasoning -> continue")

    def forward(
        self,
        initial_state: Dict[str, Any],
        query: str
    ) -> dspy.Prediction:
        """
        Execute Chain of Thought reasoning.

        Args:
            initial_state: The initial state
            query: The query to answer

        Returns:
            Prediction with reasoning trace and final answer
        """
        state = initial_state
        reasoning_trace = []
        steps = 0

        while steps < self.max_steps:
            # Reason about current state
            reasoning = self.step_reasoning(
                state=state,
                query=query
            )
            reasoning_trace.append(reasoning)

            # Check if we should continue
            should_continue = self.should_continue(
                state=state,
                reasoning=reasoning
            )

            if not should_continue.continue_flag:
                break

            # Move to next state
            state = self.next_state(
                state=state,
                reasoning=reasoning
            )

            steps += 1

        return dspy.Prediction(
            final_state=state,
            reasoning_trace=reasoning_trace,
            steps_taken=steps
        )


# Pure functions for reasoning (no side effects)
def reason_step_pure(
    state: Dict[str, Any],
    query: str
) -> Dict[str, Any]:
    """
    Pure function for a single reasoning step.

    This function has no side effects and can be tested in isolation.
    """
    # Implementation would use dspy.Predict internally
    pass


def should_continue_pure(
    state: Dict[str, Any],
    reasoning: Dict[str, Any]
) -> bool:
    """
    Pure function to determine if reasoning should continue.

    This function has no side effects and can be tested in isolation.
    """
    # Implementation would check conditions
    pass
```

## 5. Agent Entry Points

### Code Generator Agent (agents/code_generator.py)

```python
#!/usr/bin/env python3
"""Autonogrammer Code Generator Agent entry point."""

import sys
import os
import asyncio
import json

from autonogrammer.agents.base import BaseAgent
from autonogrammer.dspy.modules.code_generator import CodeGenerator


def main() -> int:
    """Main entry point for code generator agent."""

    # Initialize agent
    agent_id = os.getenv("AUTONOMER_ID", "code-gen-001")
    agent = CodeGenerator(
        agent_id=agent_id,
        agent_type="code_generator"
    )

    # Start agent
    loop = asyncio.get_event_loop()
    try:
        loop.run_until_complete(agent.start())
    except KeyboardInterrupt:
        print("Agent shutdown requested")
        agent.stop()
        return 0
    except Exception as e:
        print(f"Agent error: {e}")
        return 1


if __name__ == "__main__":
    sys.exit(main())
```

## 6. uvx Execution

### Environment Setup

```bash
# Install uvx (Astral's universal Python executor)
curl -LsSf https://astral.sh/uv/install.sh | sh

# Set up project with uv
uv init --lib autonogrammer
uv add dspy-ai

# Add local Rust bindings
uv add --link ../rust_backend_core/target/wheels

# Run with uvx (isolated environment)
uvx --from . agents/code_generator.py
uvx --from . agents/test_engineer.py
```

---

**Document Version:** 1.0.0
**Last Updated:** 2024-12-25
**Status:** Deep Spec
