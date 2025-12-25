# Autonogrammer Deep Spec: HashiNomad Cluster

## Overview

Complete HashiCorp suite integration for Autonogrammer, using Nomad for job scheduling, Consul for service discovery, Vault for secrets management, and Terraform for infrastructure provisioning.

## System Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│                  HashiCorp Stack Integration              │
├─────────────────────────────────────────────────────────────────┤
│                                                                 │
│  ┌─────────────────────────────────────────────────────┐   │
│  │         Infrastructure (Terraform)            │   │
│  │  ┌──────────┐  ┌──────────┐  ┌──────────┐   │   │
│  │  │ Nomad    │  │ Consul   │  │ Vault    │   │   │
│  │  │ Cluster  │  │ Cluster  │  │ Cluster  │   │   │
│  │  └─────┬────┘  └─────┬────┘  └─────┬────┘   │   │
│  └──────────┼─────────────────┼─────────────────┼────────┘   │
│             │                 │                 │                │
│  ┌──────────▼─────────────────▼─────────────────▼────────┐   │
│  │        Nomad Job Scheduler                  │   │
│  │  ┌──────────┐  ┌──────────┐  ┌──────────┐  │   │
│  │  │Agent Jobs│  │Cron Jobs │  │System Jobs│  │   │
│  │  └──────────┘  └──────────┘  └──────────┘  │   │
│  └──────────────────────────────────────────────────────┘   │
│                          ↕                                 │
│  ┌──────────────────────────────────────────────────────┐   │
│  │        Service Discovery (Consul)            │   │
│  │  ┌──────────┐  ┌──────────┐  ┌──────────┐   │   │
│  │  │Agent Reg │  │Health    │  │KV Store  │   │   │
│  │  │istration │  │Checks    │  │          │   │   │
│  │  └──────────┘  └──────────┘  └──────────┘   │   │
│  └──────────────────────────────────────────────────────┘   │
│                          ↕                                 │
│  ┌──────────────────────────────────────────────────────┐   │
│  │        Secrets Management (Vault)              │   │
│  │  ┌──────────┐  ┌──────────┐  ┌──────────┐   │   │
│  │  │Key-Value │  │PKI       │  │Dynamic   │   │   │
│  │  │ Secrets  │  │  Secrets  │  │ Secrets  │   │   │
│  │  └──────────┘  └──────────┘  └──────────┘   │   │
│  └──────────────────────────────────────────────────────┘   │
│                                                                 │
└─────────────────────────────────────────────────────────────────┘
```

## 1. Nomad Job Specifications

### Code Generator Job (nomad/jobs/code_generator.nomad)

```hcl
job "autonogrammer-code-generator" {
  datacenters = ["dc1"]

  type = "service"

  constraint {
    attribute = "${attr.kernel.name}"
    value     = "linux"
  }

  constraint {
    attribute = "${meta.autonogrammer}"
    value     = "true"
  }

  group "agents" {
    count = 3

    restart {
      attempts = 3
      delay    = "30s"
      interval  = "5m"
      mode     = "fail"
    }

    task "code_generator" {
      driver = "exec"

      config {
        command = "uvx"
        args    = [
          "--from", "/app/agents/code_generator.py"
        ]

        env = {
          PYTHONPATH          = "/app/src"
          AUTONOMER_ID      = "${NOMAD_ALLOC_ID}"
          AUTONOMER_TYPE    = "code_generator"
          AUTONOMER_ADDR    = "http://nomad.service.consul:4646"
          CONSUL_ADDR        = "http://consul.service.consul:8500"
          VAULT_ADDR        = "http://vault.service.consul:8200"
          RPQE_MODE         = "enabled"
          TARGET_COHERENCE  = "0.98"
        }
      }

      resources {
        cpu    = 500  # 500 MHz
        memory = 2048 # 2 GB
        network {
          mbits = 100
          dynamic_ports = ["http", "debug"]
        }
      }

      # Service discovery
      service {
        name = "autonogrammer-code-generator"
        tags = ["agent", "rpqe", "code-generation"]
        port = "http"

        check {
          type     = "http"
          path     = "/health"
          interval = "10s"
          timeout  = "5s"
          failures = 3
        }

        connect {
          sidecar_service = {}
        }
      }

      # Vault integration
      vault {
        policies      = ["autonogrammer-secrets"]
        change_mode  = "restart"

        env {
          PYTHON_KEY = "secret/data/autonogrammer/python-key"
          API_KEY    = "secret/data/autonogrammer/api-key"
          RPQE_KEY   = "secret/data/autonogrammer/rpqe-key"
        }
      }

      # RPQE-specific configuration
      meta {
        rpqe_enabled    = "true"
        coherence_mode  = "photonic"
        superposition   = "enabled"
        entanglement   = "enabled"
      }
    }
  }

  # Update strategy for zero-downtime deployment
  update {
    max_parallel     = 1
    health_check     = "Checks"
    min_healthy_time = "30s"
    healthy_deadline = "5m"
    auto_revert     = true
    auto_promote     = true
    canary          = 1
    stagger         = "30s"
  }
}
```

### Test Engineer Job (nomad/jobs/test_engineer.nomad)

```hcl
job "autonogrammer-test-engineer" {
  datacenters = ["dc1"]

  type = "service"

  group "agents" {
    count = 2

    task "test_engineer" {
      driver = "exec"

      config {
        command = "uvx"
        args    = [
          "--from", "/app/agents/test_engineer.py"
        ]

        env = {
          PYTHONPATH          = "/app/src"
          AUTONOMER_ID      = "${NOMAD_ALLOC_ID}"
          AUTONOMER_TYPE    = "test_engineer"
          AUTONOMER_ADDR    = "http://nomad.service.consul:4646"
          CONSUL_ADDR        = "http://consul.service.consul:8500"
          RPQE_MODE         = "enabled"
          TARGET_COHERENCE  = "0.96"
        }
      }

      resources {
        cpu    = 300
        memory = 1024
        network {
          mbits = 100
          dynamic_ports = ["http"]
        }
      }

      service {
        name = "autonogrammer-test-engineer"
        tags = ["agent", "rpqe", "testing"]
        port = "http"

        check {
          type     = "http"
          path     = "/health"
          interval = "10s"
          timeout  = "5s"
        }

        connect {
          sidecar_service = {
            "autonogrammer-code-generator"
          }
        }
      }

      # Entanglement with code generator
      connect {
        sidecar_service {
          name = "autonogrammer-code-generator"
        }
      }
    }
  }
}
```

### Review Agent Job with Periodic Tasks (nomad/jobs/review_agent.nomad)

```hcl
job "autonogrammer-review-agent" {
  datacenters = ["dc1"]

  type = "service"

  # Periodic review task
  periodic {
    cron = "0 */30 * * * *"  # Every 30 minutes
    prohibit_overlap = true
    time_zone        = "UTC"
  }

  group "reviewer" {
    count = 2

    task "review_agent" {
      driver = "exec"

      config {
        command = "uvx"
        args    = [
          "--from", "/app/agents/review_agent.py",
          "--periodic"
        ]

        env = {
          PYTHONPATH       = "/app/src"
          REVIEW_INTERVAL = "30m"
          COHERENCE_CHECK = "true"
        }
      }

      resources {
        cpu    = 400
        memory = 1536
        network {
          mbits = 100
          dynamic_ports = ["http"]
        }
      }

      service {
        name = "autonogrammer-review-agent"
        tags = ["agent", "rpqe", "review", "periodic"]
        port = "http"
      }
    }
  }
}
```

### Coherence Monitor Batch Job (nomad/jobs/coherence_monitor.nomad)

```hcl
job "autonogrammer-coherence-monitor" {
  datacenters = ["dc1"]

  type = "batch"

  periodic {
    cron = "*/5 * * * *"  # Every 5 minutes
    prohibit_overlap = true
  }

  parameterized {
    payload = "forbidden"
    meta_required = []
  }

  group "monitor" {
    task "coherence_check" {
      driver = "exec"

      config {
        command = "python3"
        args    = [
          "-m",
          "autonogrammer.chaos.orchestrate",
          "check-coherence",
          "--threshold", "0.90"
        ]

        env = {
          PYTHONPATH   = "/app/src"
          NOMAD_ADDR   = "http://nomad.service.consul:4646"
          CONSUL_ADDR  = "http://consul.service.consul:8500"
        }
      }

      resources {
        cpu    = 200
        memory = 512
      }

      # Dispatch to specific agents
      dispatch_payload {
        meta_keys = ["agent_id"]
      }
    }
  }
}
```

## 2. Consul Service Configuration

### Agent Service Registration (consul/services/agent.hcl)

```hcl
service {
  name = "autonogrammer-agent"
  tags = ["agent", "rpqe", "autonomous"]
  address = "${private_ip}"
  port = 8080

  # Health checks
  check {
    id                          = "agent-health"
    name                        = "Agent Health Check"
    http                        = "http://localhost:8080/health"
    interval                    = "10s"
    timeout                     = "5s"
    failures_before_critical     = 3
    success_before_passing      = 2

    # Coherence check
    check {
      id                          = "coherence-check"
      name                        = "Coherence Check"
      http                        = "http://localhost:8080/coherence"
      interval                    = "5s"
      timeout                     = "2s"
      deregister_critical_service_after = "5m"
    }

    # RPQE-specific checks
    check {
      id                          = "superposition-check"
      name                        = "Superposition Check"
      http                        = "http://localhost:8080/superposition/active"
      interval                    = "15s"
      timeout                     = "5s"
    }

    check {
      id                          = "entanglement-check"
      name                        = "Entanglement Check"
      http                        = "http://localhost:8080/entanglement/status"
      interval                    = "10s"
      timeout                     = "3s"
    }
  }

  # Connect sidecar for service mesh
  connect {
    sidecar_service {
      proxy {
        upstreams {
          destination_name = "autonogrammer-code-generator"
          local_bind_port  = 8081
        }
      }
    }
  }
}

# Coherence Guardian service
service {
  name = "autonogrammer-coherence-guardian"
  tags = ["rpqe", "coherence", "monitoring"]
  address = "${private_ip}"
  port = 9090

  check {
    id                       = "guardian-health"
    name                     = "Coherence Guardian Health"
    http                     = "http://localhost:9090/health"
    interval                 = "5s"
    timeout                  = "2s"
  }
}
```

### Service Discovery for Entanglement (consul/services/entanglement.hcl)

```hcl
# Service mesh configuration for entanglement
service {
  name = "autonogrammer-entanglement-service"
  tags = ["entanglement", "rpqe", "quantum"]
  port = 0

  # KV store for entanglement mapping
  kv {
    path = "autonogrammer/entanglements"
  }

  # Service resolution for entangled pairs
  connect {
    sidecar_service {
      proxy {
        # Allow cross-service communication
        config {
          protocol = "tcp"
        }
      }
    }
  }
}

# KV entries for entanglement pairs
kv {
  path = "autonogrammer/entanglements"
  data = <<EOT
{
  "code-generator-1": {
    "entangled_with": ["test-engineer-1", "review-agent-1"],
    "correlation_strength": 0.95,
    "last_sync": 1703507200000
  },
  "test-engineer-1": {
    "entangled_with": ["code-generator-1"],
    "correlation_strength": 0.95,
    "last_sync": 1703507200000
  }
}
EOT
}
```

## 3. Vault Secrets Configuration

### Secrets Structure (vault/policies/autonogrammer.hcl)

```hcl
# Policy for Autonogrammer secrets
path "secret/data/autonogrammer" {
  capabilities = ["create", "read", "update", "delete", "list"]
}

path "secret/data/autonogrammer/*" {
  capabilities = ["read"]
}

# PKI for agent certificates
path "pki/issue/autonogrammer" {
  capabilities = ["create", "update"]
}

path "pki/cert/autonogrammer" {
  capabilities = ["read"]
}
```

### Python Secrets (vault/data/python.secrets.hcl)

```hcl
python {
  api_key = "sk-1234567890abcdef"
  python_key = "uv-secret-key-xyz"
}
```

### RPQE Secrets (vault/data/rpqe.secrets.hcl)

```hcl
rpqe {
  coherence_key = "cph-secure-abc123"
  superposition_salt = "sp-salt-456def"
  entanglement_secret = "ent-789ghi"
  gate_secret = "gate-012jkl"

  # Post-quantum keys (Kyber)
  post_quantum {
    kyber_private_key = "kyber-priv-key"
    kyber_public_key = "kyber-pub-key"
  }
}
```

### Database Secrets (vault/data/database.secrets.hcl)

```hcl
database {
  postgresql {
    host = "postgres.service.consul"
    port = 5432
    database = "autonogrammer"
    username = "autonogrammer_user"
    password = "db-password-secure"
  }

  redis {
    host = "redis.service.consul"
    port = 6379
    password = "redis-password-secure"
  }
}
```

### Nomad Integration (vault/nomad/integration.hcl)

```hcl
nomad {
  # Vault token for Nomad
  token = "nomad-vault-token"

  # Role for Nomad jobs
  role = "nomad-role"

  # Policies
  policies = [
    "autonogrammer-secrets",
    "autonogrammer-pki"
  ]
}
```

## 4. Terraform Infrastructure

### Nomad Cluster Configuration (terraform/nomad/main.tf)

```hcl
terraform {
  required_version = ">= 1.5"
  required_providers {
    consul = ">= 2.15"
    vault  = ">= 3.5"
  }

  backend "consul" {
    path = "autonogrammer/nomad"
  }
}

provider "consul" {
  address = var.consul_address
  token    = var.consul_token
}

provider "vault" {
  address = var.vault_address
  token    = var.vault_token
}

variable "datacenter" {
  default = "dc1"
}

variable "region" {
  default = "us-east-1"
}

variable "nomad_servers" {
  type    = map(string)
  default = {
    "nomad-1" = "10.0.1.10"
    "nomad-2" = "10.0.1.11"
    "nomad-3" = "10.0.1.12"
  }
}

# Nomad Server Configuration
resource "consul_keys_prefix" "nomad_config" {
  path_prefix = "nomad/config"

  subkeys = {
    "datacenter"  = var.datacenter
    "region"     = var.region
    "enable_debug" = true
  }
}

resource "nomad_job" "consul_agent" {
  jobspec = file("${path.module}/nomad/jobs/consul_agent.nomad")
}

# Nomad Client Configuration
resource "nomad_acl_policy" "agent_policy" {
  name        = "agent-policy"
  description = "Policy for Autonogrammer agents"

  rules_hcl = <<EOF
namespace "default" {
  policy       = "read"
  capabilities = ["list", "read"]
}

namespace "autonogrammer" {
  policy       = "write"
  capabilities = ["list", "read", "write", "delete"]
}
EOF
}

# Network ACLs for agent communication
resource "consul_acl_policy" "agent_communication" {
  name        = "agent-communication"
  description = "Allow agents to communicate"

  rules_hcl = <<EOF
service "" {
  policy = "write"
}

key "autonogrammer/entanglements" {
  policy = "write"
}
EOF
}
```

### Consul Cluster Configuration (terraform/consul/main.tf)

```hcl
terraform {
  required_version = ">= 1.5"
  required_providers {
    local = ">= 2.4"
  }

  backend "consul" {
    path = "autonogrammer/consul"
  }
}

provider "local" {}

variable "consul_servers" {
  type    = list(string)
  default = ["10.0.1.20", "10.0.1.21", "10.0.1.22"]
}

# Consul Server Configuration
resource "consul_config_entry" "consul_server" {
  name = "consul"

  config = {
    datacenter        = "dc1"
    region           = "us-east-1"
    data_dir         = "/opt/consul/data"
    server           = true
    bootstrap_expect = 3
    ui               = true
    client_addr      = "0.0.0.0"
    bind_addr        = "0.0.0.0"
    advertise_addr   = "${local_ip}"

    # Enable service mesh
    connect {
      enabled = true
    }

    # ACLs
    acl = {
      enabled                  = true
      default_policy            = "deny"
      down_policy              = "extend-cache"
      enable_token_persistence = true
    }
  }
}

# Service mesh configuration
resource "consul_config_entry" "service_mesh" {
  name = "service_mesh"

  config = {
    connect {
      enabled = true

      # CA for mTLS
      ca_config = {
        provider = "consul"
      }
    }
  }
}

# Intentions for service communication
resource "consul_intention" "code_to_test" {
  source_name      = "autonogrammer-code-generator"
  destination_name = "autonogrammer-test-engineer"
  action          = "allow"
  meta = {
    entanglement = "true"
  }
}

resource "consul_intention" "test_to_code" {
  source_name      = "autonogrammer-test-engineer"
  destination_name = "autonogrammer-code-generator"
  action          = "allow"
  meta = {
    entanglement = "true"
  }
}
```

### Vault Cluster Configuration (terraform/vault/main.tf)

```hcl
terraform {
  required_version = ">= 1.5"
  required_providers {
    vault = ">= 3.5"
  }

  backend "consul" {
    path = "autonogrammer/vault"
  }
}

provider "vault" {
  address = var.vault_address
  token    = var.vault_token
}

variable "vault_servers" {
  type    = list(string)
  default = ["10.0.1.30", "10.0.1.31", "10.0.1.32"]
}

# Enable KV secrets engine
resource "vault_mount" "kv" {
  path        = "secret"
  type        = "kv"
  description = "KV secrets engine for Autonogrammer"

  options = {
    version = "2"
  }
}

# Enable PKI secrets engine
resource "vault_mount" "pki" {
  path        = "pki"
  type        = "pki"
  description = "PKI secrets engine for agent certificates"

  config = {
    ttl = "8760h"  # 1 year
  }
}

# Nomad integration
resource "vault_nomad_secret_backend" "nomad" {
  backend      = "nomad"
  description = "Nomad secrets backend"

  config = {
    ttl = "24h"
  }
}

# Auth methods
resource "vault_auth_backend" "token" {
  type        = "token"
  description = "Token auth backend"

  tune {
    max_lease_ttl = "72h"
    default_lease_ttl = "24h"
  }
}

# Audit logging
resource "vault_audit_device" "file" {
  type        = "file"
  description = "File audit device"

  options = {
    file_path = "/var/log/vault/audit.log"
  }
}
```

## 5. Consul Templates

### Agent Configuration Template (consul/templates/agent_config.ctmpl)

```consul-template
{{with secret "secret/data/autonogrammer/python"}}
PYTHON_API_KEY="{{.Data.python.api_key}}"
{{end}}

{{with secret "secret/data/autonogrammer/rpqe"}}
RPQE_COHERENCE_KEY="{{.Data.rpqe.coherence_key}}"
RPQE_SUPERPOSITION_SALT="{{.Data.rpqe.superposition_salt}}"
{{end}}

{
  "autonogrammer": {
    "id": "{{env "NOMAD_ALLOC_ID"}}",
    "type": "{{env "AUTONOMER_TYPE"}}",
    "datacenter": "{{node.Datacenter}}",
    "region": "{{node.Region}}",
    "consul_addr": "{{key "consul/config"}}/client_addr",
    "vault_addr": "{{key "vault/config"}}/address",

    "rpqe": {
      "mode": "{{env "RPQE_MODE" | default "enabled"}}",
      "target_coherence": {{env "TARGET_COHERENCE" | default 0.95}},
      "max_superposition_branches": 10,
      "max_entanglement_depth": 3
    },

    "python": {
      "api_key": "{{PYTHON_API_KEY}}"
    },

    "rpqe_keys": {
      "coherence": "{{RPQE_COHERENCE_KEY}}",
      "superposition": "{{RPQE_SUPERPOSITION_SALT}}"
    }
  }
}
```

### Entanglement Configuration Template (consul/templates/entanglement.ctmpl)

```consul-template
{{range $index, $service := service "autonogrammer-*"}}
{{if $index > 0}}
,
{{end}}
{
  "agent_id": "{{.ID}}",
  "address": "{{.Address}}",
  "port": {{.Port}},
  "tags": {{.Tags | toJSON}},
  "meta": {{.ServiceMeta | toJSON}}
}
{{end}}
```

## 6. Monitoring & Health Checks

### Nomad Job Telemetry (nomad/telemetry/prometheus.tf)

```hcl
resource "prometheus_scrape_config" "nomad_jobs" {
  job_name = "autonogrammer-nomad"

  static_configs {
    targets = [
      "nomad-1:4646",
      "nomad-2:4646",
      "nomad-3:4646"
    ]
  }

  metrics_path = "/v1/metrics"
  scrape_interval = "15s"
}

# Consul telemetry
resource "prometheus_scrape_config" "consul" {
  job_name = "autonogrammer-consul"

  static_configs {
    targets = [
      "consul-1:8500",
      "consul-2:8500",
      "consul-3:8500"
    ]
  }

  metrics_path = "/v1/agent/metrics"
  scrape_interval = "15s"
}
```

---

**Document Version:** 1.0.0
**Last Updated:** 2024-12-25
**Status:** Deep Spec
