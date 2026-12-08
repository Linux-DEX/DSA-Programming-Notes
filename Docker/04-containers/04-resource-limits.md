---
title: Resource limits
section: 04-containers
level: Intermediate
docker_version: "28.0"
tags: [docker, containers, limits, cgroups]
status: draft
---

# Resource limits

## 1. Summary

Docker limits CPU, memory, and I/O with `cgroups`. `--memory` sets a hard memory limit. `--cpus` sets a CPU quota. Without a limit, one container can use all host resources.

## 2. Why it matters

A container without a memory limit can trigger the host OOM killer and kill unrelated processes. A CPU limit keeps one noisy service from starving the others.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **`--memory`** | Hard memory limit. |
| **`--memory-swap`** | Memory plus swap. |
| **`--cpus`** | CPU quota in cores, for example `1.5`. |
| **`--cpu-shares`** | Relative CPU weight under contention. |
| **OOM kill** | The kernel kills a process that exceeds the limit. |

## 4. How it works

1. The daemon writes the limits into the container `cgroup`.
2. The kernel enforces memory and CPU quotas.
3. Memory over the hard limit triggers the OOM killer inside the `cgroup`.
4. `--cpus` uses the CFS quota: `--cpus 0.5` is 50 ms per 100 ms.
5. `--cpu-shares` applies only when the CPU is busy.

> **NOTE:** Swapping hides memory pressure and makes latency worse. Set `--memory-swap` equal to `--memory` to disable swap for the container.

## 5. Diagrams

```mermaid
flowchart TD
  C[Container] --> CG[cgroup]
  CG --> M[Memory limit]
  CG --> P[CPU quota]
  M --> K[Kernel]
  P --> K
```

The diagram shows who enforces the limit.

```mermaid
sequenceDiagram
  participant A as App
  participant K as Kernel
  A->>K: Allocate memory
  K-->>A: Allow under limit
  A->>K: Exceed limit
  K-->>A: OOM kill
```

The sequence shows a hard memory limit.

## 6. Example

```bash
docker run -d --name app \
  --memory 512m --memory-swap 512m \
  --cpus 1.0 \
  --pids-limit 200 \
  --blkio-weight 500 \
  nginx:1.27
```

## 7. Procedure

1. Do this: run with a memory limit **(changes the host)**.
   ```bash
   docker run -d --name lim --memory 128m alpine:3.20 sleep 600
   ```
2. Do this: read the limit.
   ```bash
   docker inspect lim --format '{{.HostConfig.Memory}}'
   ```
3. Do this: watch the use.
   ```bash
   docker stats --no-stream lim
   ```
4. Do this: change the limit on a live container **(changes the host)**.
   ```bash
   docker update --memory 256m lim
   ```
5. Do this: remove it **(changes the host)**.
   ```bash
   docker rm -f lim
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| Exit code 137 | The kernel killed the process, often for OOM. | Raise `--memory`, or fix the leak. |
| Container is slow with low CPU | `--cpus` is too small. | Raise the quota. |
| `--memory-swap` error | Swap value is lower than memory. | Set it equal or higher. |
| Host runs out of memory | No limits set. | Set limits on every container. |

## 9. Best practices

1. Always set `--memory`.
2. Set `--cpus` for latency-sensitive services.
3. Set `--pids-limit` to stop fork bombs.
4. Measure first, then set the limit.
5. Use `docker stats` and the OOM counter in `inspect`.

## 10. Related topics

- [Health checks and restart policies](05-healthchecks-restart.md)
- [`docker run` flags](02-run-flags.md)
- [Troubleshooting](../08-operations/02-troubleshooting.md)

## 11. Check yourself

1. Which flag sets a hard memory limit?
2. What does exit code 137 mean?
3. Which flag sets a CPU quota in cores?
4. Why disable swap for a database container?

<details>
<summary>Answers</summary>

1. `--memory`.
2. The process was killed with `SIGKILL` (128+9), often by the OOM killer.
3. `--cpus`.
4. Swap adds latency and hides memory pressure; databases prefer a hard limit.

</details>

## 12. Quick reference

```bash
docker run --memory 512m --cpus 1.0 IMG
docker update --memory 1g --cpus 2 c
docker stats --no-stream
docker inspect c --format '{{.State.OOMKilled}}'
```
