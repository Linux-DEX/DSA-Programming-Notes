---
title: Dependencies and health checks
section: 07-compose
level: Intermediate
docker_version: "28.0"
tags: [docker, compose, depends_on, healthcheck]
status: draft
---

# Dependencies and health checks

## 1. Summary

`depends_on` controls start and stop order. The short form waits only for the container to start. The long form with `condition: service_healthy` waits for the health check to pass. `restart: true` restarts a dependent service when its dependency restarts.

## 2. Why it matters

A database takes seconds to accept connections. An app that starts first and exits is a common Compose fault. A health condition fixes the order without a retry loop in the code.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **`depends_on`** | Start order between services. |
| **`condition`** | `service_started`, `service_healthy`, `service_completed_successfully`. |
| **`healthcheck`** | The test that supplies the healthy state. |
| **`restart`** | Restart the dependent when the dependency restarts. |

## 4. How it works

1. Compose builds a dependency graph from `depends_on`.
2. It starts services with no dependencies first.
3. With `service_healthy` it polls the health status.
4. It starts the dependent only after the condition is true.
5. On `down` it stops in reverse order.

> **NOTE:** `depends_on` does not retry a failed service. Add a restart policy for that.

## 5. Diagrams

```mermaid
flowchart TD
  DB[db healthy] --> API[api start]
  API --> WEB[web start]
```

The diagram shows the start order.

```mermaid
sequenceDiagram
  participant C as Compose
  participant D as db
  participant A as api
  C->>D: Start
  C->>D: Poll health
  D-->>C: healthy
  C->>A: Start
```

The sequence shows the health wait.

## 6. Example

```yaml
services:
  db:
    image: postgres:16
    healthcheck:
      test: ["CMD-SHELL", "pg_isready -U postgres"]
      interval: 5s
      timeout: 3s
      retries: 5
      start_period: 10s

  api:
    build: .
    depends_on:
      db:
        condition: service_healthy
        restart: true
```

## 7. Procedure

1. Do this: validate the file.
   ```bash
   docker compose config
   ```
2. Do this: start the stack **(changes the host)**.
   ```bash
   docker compose up -d
   ```
3. Do this: watch the health state.
   ```bash
   docker compose ps
   ```
4. Do this: check the health log.
   ```bash
   docker inspect $(docker compose ps -q db) --format '{{json .State.Health}}'
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| API exits at once | Started before the database was ready. | Add `condition: service_healthy`. |
| Stack waits forever | The health check never passes. | Test the check command inside the container. |
| `dependency failed to start` | A dependency exited. | Read `docker compose logs <service>`. |
| Stop order is slow | Long timeouts in a service. | Set `stop_grace_period`. |

## 9. Best practices

1. Give every stateful service a health check.
2. Use the long form of `depends_on`.
3. Set `start_period` for slow starts.
4. Keep the health command cheap.
5. Test the stack from a clean state.

## 10. Related topics

- [`compose.yaml`](01-compose-file.md)
- [Health checks and restart policies](../04-containers/05-healthchecks-restart.md)
- [Compose commands](02-compose-commands.md)

## 11. Check yourself

1. Which condition waits for the health check?
2. Does `depends_on` retry a failed dependency?
3. Which option restarts a dependent service?

<details>
<summary>Answers</summary>

1. `service_healthy`.
2. No.
3. `restart: true` inside `depends_on`.

</details>

## 12. Quick reference

```bash
docker compose config
docker compose up -d
docker compose ps
docker compose logs db
docker inspect $(docker compose ps -q db) --format '{{.State.Health.Status}}'
```
