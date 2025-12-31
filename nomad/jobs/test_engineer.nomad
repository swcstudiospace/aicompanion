# Nomad Job: TestEngineer Agent (Entangled with CodeGenerator)

job "autonogrammer-test-engineer" {
  datacenters = ["dc1"]

  group "test-engineer" {
    count = 2

    restart {
      attempts = 3
      delay    = "30s"
      interval = "5m"
      mode     = "fail"
    }

    task "run-agent" {
      driver = "exec"

      config {
        image = "swcstudio/autonogrammer-python:latest"

        command = "uvx"
        args = [
          "--from", ".",
          "agents/test_engineer.py"
        ]

        env = {
          RPQE_ENABLED = "true"
          ENTANGLEMENT_PAIR = "code-generator-01"
          COHERENCE_THRESHOLD = "0.95"
          CRITICAL_PATH_COVERAGE = "90"
          AUTOQC_MIN_SCORE = "80.0"
        }
      }

      resources {
        cpu    = 500
        memory = 1024
        network {
          mbits = 100
          dynamic_ports = []
        }
      }

      services {
        name = "test-engineer"
        tags = ["autonogrammer", "agent", "rpqe", "entangled"]
        port = "http" {
          to = 8080
        }
        check {
          type     = "tcp"
          interval = "10s"
          timeout  = "2s"
          failures = 3
        }
      }

      # Entanglement configuration
      connect {
        sidecar_service {
          name = "code-generator"
        }
      }
    }
  }
}
