# Nomad Job: CodeGenerator Agent

job "autonogrammer-code-generator" {
  datacenters = ["dc1"]

  group "code-generator" {
    count = 3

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
          "agents/code_generator.py"
        ]

        env = {
          RPQE_ENABLED = "true"
          SUPERPOSITION_BRANCHES = "5"
          COHERENCE_THRESHOLD = "0.95"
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
        name = "code-generator"
        tags = ["autonogrammer", "agent", "rpqe"]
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

      vault {
        policies = ["autonogrammer-secrets"]
      }
    }
  }
}
