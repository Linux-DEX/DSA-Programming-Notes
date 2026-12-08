---
title: Health checks and restart policies
section: 04-containers
level: Intermediate
docker_version: "28.0"
tags: [docker, containers, healthcheck, restart]
status: draft
---

# Health checks and restart policies

## 1. Summary

A health check runs a command inside the container and records `healthy` or `unhealthy`. A restart policy decides if Docker starts the container again after it stops. The two work together: a health check reports, a restart policy acts. Docker does not restart an unhealthy container by itself.

## 2. Why it matters

A process can run and still fail: a deadlock, a lost database link, a full disk. Without a health check, the crash is silent. Without a restart policy, a stopped container stays stopped after a daemon restart.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **`HEALTHCHECK`** | Dockerfile instruction for the test. |
| **`--health-cmd`** | The same test on the command line. |
| **`no`** | Default restart policy. Do not restart. |
| **`on-failure[:N]`** | Restart only on a non-zero exit. |
| **`unless-stopped`** | Restart always, except after a manual stop. |

## 4. How it works

1. Docker runs the health command every `interval`.
2. It waits up to `timeout` for a result.
3. After `retries` failures the state becomes `unhealthy`.
4. `start-period` gives a slow app time before failures count.
5. The restart policy applies when the process exits, not when the health fails.

> **NOTE:** A container that is `unhealthy` keeps running. Use an external tool, or a health-aware proxy, to act on the state.

## 5. Diagrams

```mermaid
stateDiagram-v2
  [*] --> Starting
  Starting --> Healthy: check passes
  Healthy --> Unhealthy: retries fail
  Unhealthy --> Healthy: check passes
```

The diagram shows the health states.

```mermaid
sequenceDiagram
  participant D as Daemon
  participant C as Container
  D->>C: Run health cmd
  C-->>D: Exit 0
  D->>D: Mark healthy
```

The sequence shows one health check.

## 6. Example

```dockerfile
HEALTHCHECK --interval=30s --timeout=3s --start-period=20s --retries=3 \
  CMD wget -qO- http://127.0.0.1:8080/healthz || exit 1
```

```bash
docker run -d --name web --restart unless-stopped -p 8080:80 nginx:1.27
docker inspect web --format '{{.State.Health.Status}}'
```

## 7. Procedure

1. Do this: run with a restart policy **(changes the host)**.
   ```bash
   docker run -d --name web --restart unless-stopped nginx:1.27
   ```
2. Do this: read the policy.
   ```bash
   docker inspect web --format '{{.HostConfig.RestartPolicy.Name}}'
   ```
3. Do this: check the health state.
   ```bash
   docker inspect web --format '{{.State.Health.Status}}'
   ```
4. Do this: kill the process and watch the restart.
   ```bash
   docker kill web && sleep 3 && docker ps --filter name=web
   ```
5. Do this: remove it **(changes the host)**.
   ```bash
   docker rm -f web
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| Container restarts forever | The app exits with an error. | Read the logs and fix the cause. |
| No restart after a daemon restart | Policy is `no`. | Use `unless-stopped`. |
| Health is always `unhealthy` | The check command is missing in the image. | Use a tool that exists, or install `curl`. |
| Restart storm hits the database | A dependency is down. | Add backoff, or use `on-failure:5`. |

## 9. Best practices

1. Use `unless-stopped` for services.
2. Use `on-failure:3` for batch jobs.
3. Keep the health check cheap and local.
4. Set `start-period` for slow starts.
5. Alert on `unhealthy`. Do not rely on the policy alone.

## 10. Related topics

- [Container lifecycle](01-container-lifecycle.md)
- [Resource limits](04-resource-limits.md)
- [Dependencies and health checks](../07-compose/04-dependencies-healthchecks.md)

## 11. Check yourself

1. Does Docker restart an unhealthy container automatically?
2. Which policy restarts after a manual stop?
3. Which option gives a slow app time to start?
4. Which command shows the health state?

<details>
<summary>Answers</summary>

1. No.
2. `always`. `unless-stopped` does not.
3. `--start-period`.
4. `docker inspect --format '{{.State.Health.Status}}'`.

</details>

## 12. Quick reference

```bash
docker run -d --restart unless-stopped IMG
docker inspect c --format '{{.HostConfig.RestartPolicy.Name}}'
docker inspect c --format '{{.State.Health.Status}}'
docker update --restart on-failure:3 c
```
