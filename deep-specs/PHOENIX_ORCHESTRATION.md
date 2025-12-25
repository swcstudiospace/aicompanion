# Autonogrammer Deep Spec: Phoenix/Elixir Orchestration

## Overview

Elixir/Phoenix provides the orchestration layer, managing AgentOS swarm coordination, real-time communication via Phoenix Channels, and integration with HashiCorp Nomad for job scheduling.

## System Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│              Phoenix/Elixir Orchestration Layer                │
├─────────────────────────────────────────────────────────────────┤
│                                                                 │
│  ┌─────────────────────────────────────────────────────┐     │
│  │         Phoenix Application (Web & Real-time)       │     │
│  │  ┌──────────┐  ┌──────────┐  ┌──────────┐   │     │
│  │  │ Endpoint │  │ Channel  │  │ Presence  │   │     │
│  │  │ Router   │  │ Handler  │  │ Tracker  │   │     │
│  │  └─────┬────┘  └─────┬────┘  └─────┬────┘   │     │
│  └────────┼────────────────┼─────────────────┼────────┘     │
│           │                │                 │                │
│  ┌────────▼────────────────▼─────────────────▼────────┐   │
│  │           AgentOS Swarm Coordinator               │   │
│  │  ┌──────────┐  ┌──────────┐  ┌──────────┐  │   │
│  │  │ Swarm    │  │ Task     │  │ Agent    │  │   │
│  │  │ Manager  │  │ Scheduler│  │ Lifecycle│  │   │
│  │  └─────┬────┘  └─────┬────┘  └─────┬────┘  │   │
│  └────────┼────────────────┼─────────────────┼────────┘   │
│           │                │                 │                │
│  ┌────────▼────────────────▼─────────────────▼────────┐   │
│  │         Elixir Supervision Tree                 │   │
│  │  ┌──────────┐  ┌──────────┐  ┌──────────┐  │   │
│  │  │ Dynamic  │  │ One-for- │  │ One-for- │  │   │
│  │  │ Supervisor│  │ one      │  │ all      │  │   │
│  │  └──────────┘  └──────────┘  └──────────┘  │   │
│  └──────────────────────────────────────────────────────┘   │
│                      ↕                                 │
│  ┌──────────────────────────────────────────────────────┐   │
│  │          HashiCorp Integration                │   │
│  │  ┌──────────┐  ┌──────────┐  ┌──────────┐  │   │
│  │  │   Nomad  │  │  Consul  │  │   Vault  │  │   │
│  │  │   API    │  │  API     │  │   API    │  │   │
│  │  └──────────┘  └──────────┘  └──────────┘  │   │
│  └──────────────────────────────────────────────────────┘   │
│                                                                 │
└─────────────────────────────────────────────────────────────────┘
```

## 1. Mix Configuration

### mix.exs

```elixir
defmodule Autonogrammer.MixProject do
  use Mix.Project

  def project do
    [
      app: :autonogrammer,
      version: "2.0.0",
      elixir: "~> 1.15",
      elixirc_paths: ["lib"],
      compilers: [:phoenix, :rustler] ++ Mix.compilers(),
      start_permanent: Mix.env() == :prod,
      aliases: aliases(),
      deps: deps(),
      dialyzer: [plt_add_apps: [:mix, :elixir]],
      preferred_cli_env: [
        "release.build": [
          "NOMAD_ADDR",
          "VAULT_ADDR",
          "CONSUL_ADDR"
        ]
      ]
    ]
  end

  # Application configuration
  def application do
    [
      mod: {Autonogrammer.Application, []},
      extra_applications: [:logger, :runtime_tools],
      env: [
        {:nomad_addr, "http://localhost:4646", [
          :type, :default
        ]},
        {:vault_addr, "http://localhost:8200", [
          :type, :default
        ]},
        {:consul_addr, "http://localhost:8500", [
          :type, :default
        ]},
        {:python_interpreter, "uvx", [
          :type, :default
        ]}
      ]
    ]
  end

  # Dependencies
  defp deps do
    [
      {:phoenix, "~> 1.7.0"},
      {:phoenix_html, "~> 3.3"},
      {:phoenix_live_reload, "~> 1.4", only: :dev},
      {:phoenix_live_view, "~> 0.20"},

      # Database & State
      {:ecto_sql, "~> 3.10"},
      {:postgrex, "~> 0.17"},
      {:redix, "~> 1.1"},  # Redis for presence tracking
      {:cachex, "~> 3.6"},    # Caching layer

      # AgentOS & Swarming
      {:libcluster, "~> 3.3"},
      {:swarm, "~> 3.4"},
      {:horde, "~> 0.8"},

      # HashiCorp
      {:nomad, "~> 1.0"},
      {:consul, "~> 1.0"},
      {:vaultex, "~> 3.0"},

      # Rust bindings
      {:rustler, "~> 0.28", runtime: false},
      {:autonogrammer_core,
        path: "../rust_backend_core",
        manager: :autonogrammer_core.Rustler},

      # Python execution via uvx
      {:porcelain, "~> 0.4"},
      {:elixir_script, "~> 0.2"},

      # Utilities
      {:jason, "~> 1.4"},
      {:plug_cowboy, "~> 2.6"},
      {:telemetry, "~> 1.2"},
      {:telemetry_metrics, "~> 0.6"},
      {:req, "~> 0.4"},
      {:finch, "~> 0.17"},
    ]
  end

  # Aliases
  defp aliases do
    [
      setup: ["deps.get", "ecto.setup", "assets.setup"],
      "phx.server": "phx.server",
      "ecto.reset": ["ecto.drop", "ecto.setup"],
      "test.all": ["test", "coveralls.html"],
      "agent.start": "run agent_start.exs",
      "agent.stop": "run agent_stop.exs",
      "nomad.deploy": "run nomad_deploy.exs"
    ]
  end
end
```

## 2. Phoenix Application Structure

### Endpoint Router (Endpoint.ex)

```elixir
defmodule AutonogrammerWeb.Endpoint do
  use Phoenix.Endpoint, otp_app: :autonogrammer

  plug Plug.Static,
    at: "/", from: :autonogrammer, gzip: false,
    only: AutonogrammerWeb.static_paths()

  if code_reloading? do
    socket "/live", Phoenix.LiveReloader.Socket
    plug Phoenix.LiveReloader
    plug Phoenix.CodeReloader
  end

  plug Plug.RequestId
  plug Plug.Telemetry, event_prefix: [:phoenix, :endpoint]

  plug Plug.Parsers,
    parsers: [:urlencoded, :multipart, :json],
    pass: ["*/*"],
    json_decoder: Jason

  plug Plug.MethodOverride
  plug Plug.Head
  plug Plug.Session, store: :cookie

  plug CORSPlug, origins: ["*"]

  plug AutonogrammerWeb.Router

  # WebSocket Channels
  socket "/socket", AutonogrammerWeb.AgentChannel,
    websocket: true,
    longpoll: false

  socket "/coherence", AutonogrammerWeb.CoherenceChannel,
    websocket: true

  socket "/entanglement", AutonogrammerWeb.EntanglementChannel,
    websocket: true

  @doc """
  Callback invoked for disabling your swoosh mailbox
  while configures_swoosh is running.
  """
  def config_change(changed, _removed) do
    AutonogrammerWeb.Endpoint.config_from_env()
  end
end
```

### Router (Router.ex)

```elixir
defmodule AutonogrammerWeb.Router do
  use AutonogrammerWeb, :router

  pipeline :browser do
    plug :accepts, ["html"]
    plug :fetch_session
    plug :fetch_live_flash
    plug :put_root_layout, html: {AutonogrammerWeb.Layouts, :root}
    plug :protect_from_forgery
    plug :put_secure_browser_headers
  end

  pipeline :api do
    plug :accepts, ["json"]
    plug :fetch_session
  end

  pipeline :authenticated do
    plug AutonogrammerWeb.AuthPipeline
  end

  scope "/", AutonogrammerWeb do
    pipe_through :browser

    # Dashboard & Monitoring
    live "/dashboard", DashboardLive, :index
    live "/agents", AgentsLive, :index
    live "/coherence", CoherenceLive, :index
    live "/tasks", TasksLive, :index

    # Task submission
    resources "/tasks", TaskController, only: [:index, :create, :show]
  end

  scope "/api/v1", AutonogrammerWeb do
    pipe_through :api

    # Task submission API
    post "/tasks", TaskController, :create

    # Agent management
    get "/agents", AgentController, :index
    post "/agents/:id/start", AgentController, :start
    post "/agents/:id/stop", AgentController, :stop

    # RPQE endpoints
    get "/quantum/coherence", CoherenceController, :show
    post "/quantum/entangle", EntanglementController, :create
    get "/quantum/superposition", SuperpositionController, :show

    # Nomad integration
    get "/nomad/jobs", NomadController, :jobs
    post "/nomad/deploy", NomadController, :deploy
  end

  # WebSocket routes
  scope "/ws" do
    get "/agent/:id", AgentChannel, :join
    get "/coherence", CoherenceChannel, :join
    get "/entanglement", EntanglementChannel, :join
  end
end
```

## 3. AgentOS Swarm Coordinator

### Swarm Manager (lib/autonogrammer/swarm/manager.ex)

```elixir
defmodule Autonogrammer.Swarm.Manager do
  @moduledoc """
  Manages AgentOS swarm coordination, task distribution,
  and agent lifecycle using supervision trees.
  """

  use GenServer
  require Logger

  alias Autonogrammer.Agents.{CodeGenerator, TestEngineer, ReviewAgent}
  alias Autonogrammer.Nomad.{Job, Deployment}
  alias Autonogrammer.Consul.Service

  @default_agent_types [
    :code_generator,
    :test_engineer,
    :review_agent,
    :debug_agent,
    :arch_planner,
    :data_curator
  ]

  # Client API
  def start_link(opts) do
    GenServer.start_link(__MODULE__, opts, name: __MODULE__)
  end

  def get_swarm_state do
    GenServer.call(__MODULE__, :get_state)
  end

  def submit_task(task_spec) do
    GenServer.call(__MODULE__, {:submit_task, task_spec})
  end

  def agent_status(agent_id) do
    GenServer.call(__MODULE__, {:agent_status, agent_id})
  end

  def scale_agents(agent_type, count) do
    GenServer.call(__MODULE__, {:scale_agents, agent_type, count})
  end

  # GenServer Callbacks
  @impl true
  def init(opts) do
    Logger.info("Initializing Swarm Manager")

    # Initialize supervision tree
    children = [
      {DynamicSupervisor, strategy: :one_for_one, name: AgentSupervisor},
      {TaskScheduler, opts},
      {AgentHealthMonitor, []}
    ]

    # Connect to Nomad
    Nomad.connect(opts[:nomad_addr] || "http://localhost:4646")

    {:ok, %{
      agents: %{},
      tasks: %{},
      supervision_tree: children
    }}
  end

  @impl true
  def handle_call({:submit_task, task_spec}, _from, state) do
    Logger.info("Submitting task: #{inspect(task_spec)}")

    # Decompose task using RPQE principles
    {:ok, subtasks} = TaskScheduler.decompose(task_spec)

    # Assign subtasks to agents
    assignments = assign_subtasks(subtasks, state.agents)

    # Start agents if needed
    start_agents_for_assignments(assignments)

    # Deploy agents via Nomad
    deploy_agents(assignments)

    # Monitor task execution
    start_task_monitoring(task_spec.id, assignments)

    {:reply, {:ok, task_id: task_spec.id, assignments}, state}
  end

  @impl true
  def handle_call({:scale_agents, agent_type, count}, _from, state) do
    Logger.info("Scaling #{agent_type} to #{count} instances")

    # Create/update Nomad job
    job_spec = create_nomad_job(agent_type, count)
    {:ok, job} = Nomad.deploy(job_spec)

    # Update supervision tree
    update_supervisor_for_scaling(agent_type, count)

    {:reply, {:ok, job_id: job.id}, state}
  end

  @impl true
  def handle_call({:agent_status, agent_id}, _from, state) do
    status = case Map.get(state.agents, agent_id) do
      nil -> {:not_found, agent_id}
      agent -> agent.status
    end

    {:reply, status, state}
  end

  @impl true
  def handle_call(:get_state, _from, state) do
    {:reply, state, state}
  end

  # Private functions
  defp assign_subtasks(subtasks, available_agents) do
    # RPQE-aware assignment considering:
    # - Agent specialization
    # - Coherence requirements
    # - Entanglement needs

    Enum.map(subtasks, fn subtask ->
      suitable_agent = find_suitable_agent(subtask, available_agents)
      {subtask.id, suitable_agent.id}
    end)
  end

  defp find_suitable_agent(subtask, agents) do
    # Find agent matching specialization and coherence
    Enum.find_value(agents, fn {_id, agent} ->
      agent.type == subtask.required_type and
      agent.coherence > 0.90
    end)
  end

  defp start_agents_for_assignments(assignments) do
    Enum.each(assignments, fn {subtask_id, agent_id} ->
      ensure_agent_running(agent_id)
    end)
  end

  defp ensure_agent_running(agent_id) do
    case DynamicSupervisor.start_child(
      AgentSupervisor,
      {AgentWrapper, id: agent_id}
    ) do
      {:ok, _pid} ->
        Logger.debug("Agent #{agent_id} started")
        :ok

      {:error, {:already_started, _pid}} ->
        :ok

      {:error, reason} ->
        Logger.error("Failed to start agent #{agent_id}: #{inspect(reason)}")
        {:error, reason}
    end
  end

  defp deploy_agents(assignments) do
    # Deploy agents via Nomad
    Enum.group_by(assignments, fn {_subtask_id, agent_id} ->
      agent_type_from_id(agent_id)
    end)
    |> Enum.each(fn {agent_type, agent_assignments} ->
      count = length(agent_assignments)
      deploy_agent_type(agent_type, count)
    end)
  end

  defp deploy_agent_type(agent_type, count) do
    job_spec = %Nomad.Job{
      id: "agent-#{agent_type}",
      name: "autonogrammer-agent-#{agent_type}",
      type: "service",
      datacenters: ["dc1"],
      task_groups: [
        %Nomad.TaskGroup{
          name: "agents",
          count: count,
          tasks: [
            create_agent_task(agent_type)
          ]
        }
      ]
    }

    case Nomad.deploy(job_spec) do
      {:ok, job} ->
        Logger.info("Deployed #{count} #{agent_type} agents")
        {:ok, job}

      {:error, reason} ->
        Logger.error("Failed to deploy #{agent_type}: #{inspect(reason)}")
        {:error, reason}
    end
  end

  defp create_agent_task(agent_type) do
    # Python execution via uvx
    python_script = "agents/#{agent_type}.py"

    %Nomad.Task{
      name: "#{agent_type}",
      driver: "exec",
      config: %{
        command: System.get_env("PYTHON_INTERPRETER", "uvx"),
        args: [python_script],
        env: %{
          "PYTHONPATH" => "/app/agents",
          "AUTONOMER_ID" => "${NOMAD_ALLOC_ID}",
          "AUTONOMER_ADDR" => "http://localhost:4000"
        }
      },
      resources: %{
        cpu: 500,
        memory: 1024
      }
    }
  end

  defp start_task_monitoring(task_id, assignments) do
    # Start GenServer to monitor task progress
    TaskMonitor.start_link(%{
      task_id: task_id,
      assignments: assignments
    })
  end
end
```

### Dynamic Supervisor (lib/autonogrammer/swarm/supervisor.ex)

```elixir
defmodule Autonogrammer.Swarm.Supervisor do
  @moduledoc """
  Dynamic supervisor for agent processes.
  Implements one-for-one strategy with RPQE-aware restart policies.
  """

  use DynamicSupervisor
  require Logger

  def start_link(init_arg) do
    DynamicSupervisor.start_link(
      __MODULE__,
      init_arg,
      strategy: :one_for_one,
      name: __MODULE__
    )
  end

  def init(_init_arg) do
    # Supervisor children are started dynamically
    DynamicSupervisor.init(strategy: :one_for_one)
  end

  def start_agent(agent_type, config) do
    agent_spec = %{
      id: AgentRegistry.generate_id(agent_type),
      start: {AgentWrapper, :start_link, [agent_type, config]},
      restart: :transient,
      shutdown: 5000,
      type: :worker
    }

    DynamicSupervisor.start_child(__MODULE__, agent_spec)
  end

  def stop_agent(agent_id) do
    case DynamicSupervisor.terminate_child(__MODULE__, agent_id) do
      :ok ->
        Logger.info("Stopped agent #{agent_id}")
        :ok

      {:error, :not_found} ->
        Logger.warning("Agent #{agent_id} not found")
        {:error, :not_found}
    end
  end

  def list_agents do
    DynamicSupervisor.which_children(__MODULE__)
  end
end
```

### Agent Wrapper (lib/autonogrammer/agents/wrapper.ex)

```elixir
defmodule Autonogrammer.Agents.Wrapper do
  @moduledoc """
  Wrapper for Python agent processes executed via uvx.
  """

  use GenServer
  require Logger

  @default_timeout 300_000  # 5 minutes

  def start_link(agent_type, config) do
    agent_id = Map.get(config, :id, AgentRegistry.generate_id(agent_type))
    GenServer.start_link(__MODULE__, {agent_id, agent_type, config}, name: {:via, Registry, {AgentRegistry, agent_id}})
  end

  def execute_task(agent_id, task) do
    GenServer.call({:via, Registry, {AgentRegistry, agent_id}}, {:execute, task}, @default_timeout)
  end

  def get_status(agent_id) do
    GenServer.call({:via, Registry, {AgentRegistry, agent_id}}, :status)
  end

  # GenServer callbacks
  @impl true
  def init({agent_id, agent_type, config}) do
    Logger.info("Initializing agent #{agent_id} (#{agent_type})")

    python_process = start_python_agent(agent_type, config)

    {:ok, %{
      id: agent_id,
      type: agent_type,
      config: config,
      python_pid: python_process,
      status: :idle,
      current_task: nil,
      coherence: 1.0,
      phase: 0.0
    }}
  end

  @impl true
  def handle_call({:execute, task}, _from, state) do
    Logger.info("Agent #{state.id} executing task #{task.id}")

    # Send task to Python process
    send_task_to_python(state.python_pid, task)

    # Update state
    new_state = %{state |
      status: :busy,
      current_task: task.id
    }

    {:reply, :ok, new_state}
  end

  @impl true
  def handle_call(:status, _from, state) do
    status = %{
      id: state.id,
      type: state.type,
      status: state.status,
      current_task: state.current_task,
      coherence: state.coherence,
      phase: state.phase
    }

    {:reply, status, state}
  end

  @impl true
  def handle_info({:python_response, response}, state) do
    Logger.debug("Agent #{state.id} received response: #{inspect(response)}")

    # Process Python response
    handle_python_response(response, state)

    {:noreply, %{state | status: :idle, current_task: nil}}
  end

  @impl true
  def handle_info({:EXIT, pid, reason}, state) when pid == state.python_pid do
    Logger.error("Python process exited: #{inspect(reason)}")

    # Restart Python process according to supervision policy
    new_python_pid = start_python_agent(state.type, state.config)

    {:noreply, %{state | python_pid: new_python_pid, status: :idle}}
  end

  @impl true
  def terminate(_reason, state) do
    Logger.info("Terminating agent #{state.id}")

    # Stop Python process
    if state.python_pid && Process.alive?(state.python_pid) do
      Process.exit(state.python_pid, :shutdown)
    end

    :ok
  end

  # Private functions
  defp start_python_agent(agent_type, config) do
    # Start Python agent via uvx
    python_interpreter = System.get_env("PYTHON_INTERPRETER", "uvx")
    python_script = Path.join([:code.priv_dir(:autonogrammer), "agents", "#{agent_type}.py"])

    port = Port.open({:spawn, python_interpreter, python_script}, [:binary])

    port_data = receive do
      {:data, data} -> data
      after 5000 -> {:error, :timeout}
    end

    case port_data do
      {:ok, json_data} ->
        {:ok, agent_info} = Jason.decode(json_data)
        agent_pid = extract_pid(agent_info)
        agent_pid

      {:error, reason} ->
        Logger.error("Failed to start Python agent: #{inspect(reason)}")
        nil
    end
  end

  defp send_task_to_python(pid, task) do
    task_json = Jason.encode!(task)
    send(pid, {:command, task_json})
  end

  defp handle_python_response(response, state) do
    # Update RPQE metrics from response
    coherence = Map.get(response, "coherence", state.coherence)
    phase = Map.get(response, "phase", state.phase)

    # Send coherence update to Rust core
    Rustler.CoherenceEngine.update_coherence(state.id, coherence, phase)

    %{state | coherence: coherence, phase: phase}
  end

  defp extract_pid(agent_info) do
    Map.get(agent_info, "pid")
  end
end
```

## 4. Phoenix Channels for Real-Time Communication

### Agent Channel (lib/autonogrammer_web/channels/agent_channel.ex)

```elixir
defmodule AutonogrammerWeb.AgentChannel do
  use AutonogrammerWeb, :channel
  require Logger

  @impl true
  def join("agent:" <> agent_id, _payload, socket) do
    Logger.info("Agent #{agent_id} joined channel")

    # Track agent presence
    {:ok, socket}
  end

  @impl true
  def handle_in("task_update", payload, socket) do
    Logger.debug("Task update: #{inspect(payload)}")

    # Broadcast to other agents if entanglement needed
    broadcast(socket, "entangled_update", payload)

    {:noreply, socket}
  end

  @impl true
  def handle_in("coherence_update", payload, socket) do
    # Update coherence state in Rust core
    Rustler.CoherenceEngine.update_coherence(
      payload["agent_id"],
      payload["coherence"],
      payload["phase"]
    )

    # Broadcast coherence status
    broadcast(socket, "coherence_status", payload)

    {:noreply, socket}
  end

  @impl true
  def handle_in("entanglement_request", payload, socket) do
    Logger.debug("Entanglement request: #{inspect(payload)}")

    # Process entanglement via Rust core
    {:ok, result} = Rustler.QuantumGateRuntime.apply_cnot(
      payload["control_state"],
      payload["target_state"]
    )

    # Broadcast entanglement result
    broadcast(socket, "entanglement_established", %{
      control: payload["control_id"],
      target: payload["target_id"],
      result: result
    })

    {:noreply, socket}
  end

  @impl true
  def terminate(_reason, socket) do
    Logger.info("Agent channel terminated")
    {:ok, socket}
  end
end
```

### Coherence Channel (lib/autonogrammer_web/channels/coherence_channel.ex)

```elixir
defmodule AutonogrammerWeb.CoherenceChannel do
  use AutonogrammerWeb, :channel
  require Logger

  @impl true
  def join("coherence", _payload, socket) do
    send(self(), {:after, 1000, :broadcast_coherence})
    {:ok, socket}
  end

  @impl true
  def handle_info(:broadcast_coherence, socket) do
    # Get system coherence from Rust core
    coherence = Rustler.CoherenceEngine.get_system_coherence()

    push(socket, "coherence_update", %{
      system_coherence: coherence,
      timestamp: System.system_time(:millisecond)
    })

    # Schedule next broadcast
    send(self(), {:after, 1000, :broadcast_coherence})

    {:noreply, socket}
  end

  @impl true
  def handle_in("get_decoherence_events", _payload, socket) do
    events = Rustler.CoherenceEngine.get_decoherence_events()

    push(socket, "decoherence_events", %{
      events: events,
      timestamp: System.system_time(:millisecond)
    })

    {:noreply, socket}
  end
end
```

## 5. Live View Dashboard

### Coherence Dashboard (lib/autonogrammer_web/live/coherence_live.ex)

```elixir
defmodule AutonogrammerWeb.CoherenceLive do
  use AutonogrammerWeb, :live_view
  require Logger

  def render(assigns) do
    ~H"""
    <div class="coherence-dashboard">
      <h1>System Coherence Monitor</h1>

      <div class="metrics-grid">
        <div class="metric-card">
          <h3>System Coherence</h3>
          <div class="value"><%= @coherence %>%</div>
        </div>

        <div class="metric-card">
          <h3>Active Agents</h3>
          <div class="value"><%= @agent_count %></div>
        </div>

        <div class="metric-card">
          <h3>Entanglements</h3>
          <div class="value"><%= @entanglement_count %></div>
        </div>

        <div class="metric-card">
          <h3>Decoherence Events</h3>
          <div class="value error"><%= @decoherence_count %></div>
        </div>
      </div>

      <div class="agent-list">
        <h2>Agent Status</h2>
        <%= for agent <- @agents do %>
          <div class="agent-card">
            <span class="agent-id"><%= agent.id %></span>
            <span class="agent-type"><%= agent.type %></span>
            <span class="coherence" style="width: <%= agent.coherence * 100 %>%"></span>
            <span class="status"><%= agent.status %></span>
          </div>
        <% end %>
      </div>
    </div>
    """
  end

  def mount(_params, _session, socket) do
    if connected?(socket) do
      AutonogrammerWeb.Endpoint.subscribe("coherence")
    end

    {:ok, assign(socket, %{
      coherence: 0.0,
      agent_count: 0,
      entanglement_count: 0,
      decoherence_count: 0,
      agents: []
    })}
  end

  def handle_info({:coherence_update, payload}, socket) do
    Logger.debug("Coherence update: #{inspect(payload)}")

    {:noreply, assign(socket, %{
      coherence: payload.system_coherence * 100,
      timestamp: payload.timestamp
    })}
  end

  def handle_event("entanglement_established", _payload, socket) do
    {:noreply, update(socket, :entanglement_count, &(&1 + 1))}
  end

  def handle_event("agent_status", agents, socket) do
    {:noreply, assign(socket, :agents, agents)}
  end
end
```

## 6. HashiCorp Integration

### Nomad Deployment (lib/autonogrammer/nomad/deployment.ex)

```elixir
defmodule Autonogrammer.Nomad.Deployment do
  @moduledoc """
  Nomad deployment integration for agent jobs.
  """

  require Logger

  @nomad_addr System.get_env("NOMAD_ADDR", "http://localhost:4646")

  def deploy_job(job_spec) do
    url = "#{@nomad_addr}/v1/jobs"
    headers = [{"Content-Type", "application/json"}]

    body = Jason.encode!(job_spec)

    case Finch.build(:post, url, headers, body)
      |> Finch.request(AutonogrammerHTTPClient) do

      {:ok, %{status: 200, body: response}} ->
        {:ok, Jason.decode!(response)}

      {:ok, %{status: status, body: body}} ->
        Logger.error("Nomad deployment failed: #{status}")
        {:error, body}

      {:error, reason} ->
        Logger.error("Nomad request error: #{inspect(reason)}")
        {:error, reason}
    end
  end

  def get_job(job_id) do
    url = "#{@nomad_addr}/v1/job/#{job_id}"

    case Finch.build(:get, url, [])
      |> Finch.request(AutonogrammerHTTPClient) do

      {:ok, %{status: 200, body: response}} ->
        {:ok, Jason.decode!(response)}

      {:error, reason} ->
        {:error, reason}
    end
  end

  def list_allocations(job_id) do
    url = "#{@nomad_addr}/v1/job/#{job_id}/allocations"

    case Finch.build(:get, url, [])
      |> Finch.request(AutonogrammerHTTPClient) do

      {:ok, %{status: 200, body: response}} ->
        {:ok, Jason.decode!(response)}

      {:error, reason} ->
        {:error, reason}
    end
  end
end
```

### Consul Service Discovery (lib/autonogrammer/consul/service.ex)

```elixir
defmodule Autonogrammer.Consul.Service do
  @moduledoc """
  Consul service discovery and health checking.
  """

  require Logger

  @consul_addr System.get_env("CONSUL_ADDR", "http://localhost:8500")

  def register_service(service) do
    url = "#{@consul_addr}/v1/agent/service/register"
    headers = [{"Content-Type", "application/json"}]

    body = Jason.encode!(%{
      ID: service.id,
      Name: service.name,
      Tags: service.tags,
      Address: service.address,
      Port: service.port,
      Check: %{
        HTTP: "http://#{service.address}:#{service.port}/health",
        Interval: "10s",
        Timeout: "5s"
      }
    })

    case Finch.build(:put, url, headers, body)
      |> Finch.request(AutonogrammerHTTPClient) do

      {:ok, %{status: 200}} ->
        Logger.info("Registered service #{service.id}")
        :ok

      {:error, reason} ->
        Logger.error("Failed to register service: #{inspect(reason)}")
        {:error, reason}
    end
  end

  def discover_services(service_name) do
    url = "#{@consul_addr}/v1/agent/service/#{service_name}"

    case Finch.build(:get, url, [])
      |> Finch.request(AutonogrammerHTTPClient) do

      {:ok, %{status: 200, body: response}} ->
        {:ok, Jason.decode!(response)}

      {:error, reason} ->
        {:error, reason}
    end
  end
end
```

---

**Document Version:** 1.0.0
**Last Updated:** 2024-12-25
**Status:** Deep Spec
