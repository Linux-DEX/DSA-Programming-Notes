---
title: Troubleshooting
section: 08-operations
level: Intermediate
docker_version: "28.0"
tags: [docker, operations, troubleshooting]
status: draft
---

# Troubleshooting

## 1. Summary

Start with the container state, then the exit code, then the logs, then `docker inspect`. Most faults fall into five groups: start failure, exit, network, storage, and permissions. Check them in that order.

## 2. Why it matters

A fast, ordered check finds the cause without random changes. The exit code alone removes half the possible causes.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **Exit 0** | The process finished normally. |
| **Exit 1** | Application error. |
| **Exit 125** | Docker itself failed, before the process. |
| **Exit 126/127** | Not executable, or command not found. |
| **Exit 137** | `SIGKILL`, often OOM. |
| **Exit 143** | `SIGTERM`, often a clean stop. |

## 4. How it works

1. `docker ps -a` shows the state and the exit code.
2. `docker logs` shows the output before the exit.
3. `docker inspect` shows the config, mounts, limits, and `OOMKilled`.
4. `docker events` shows the timeline.
5. The daemon log shows failures before the container exists.

> **NOTE:** Exit 125 means Docker rejected the request. The cause is in the error message, not in the application log.

## 5. Diagrams

```mermaid
flowchart TD
  A[Container fails] --> B{State}
  B --> C[Created]
  B --> D[Exited]
  C --> E[Check image and config]
  D --> F[Check logs and code]
```

The diagram shows the first branch of the check.

```mermaid
sequenceDiagram
  participant U as User
  participant D as Daemon
  U->>D: ps -a
  D-->>U: Exit code
  U->>D: inspect
  D-->>U: Config and OOMKilled
```

The sequence shows the first two steps.

## 6. Example

```bash
docker inspect web --format '{{.State.Status}} {{.State.ExitCode}} {{.State.OOMKilled}}'
docker logs --tail=50 web
docker events --since 10m --filter container=web
```

## 7. Procedure

1. Do this: list the state and the code.
   ```bash
   docker ps -a --format 'table {{.Names}}\t{{.Status}}'
   ```
2. Do this: read the logs.
   ```bash
   docker logs --tail=100 web
   ```
3. Do this: check the limits and the kill reason.
   ```bash
   docker inspect web --format '{{.HostConfig.Memory}} {{.State.OOMKilled}}'
   ```
4. Do this: check the mounts.
   ```bash
   docker inspect web --format '{{json .Mounts}}'
   ```
5. Do this: read the daemon log.
   ```bash
   sudo journalctl -u docker --since "15 min ago"
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| Exit 127 | The command is not in the image. | Fix `ENTRYPOINT` or `CMD`. |
| Exit 137 | Memory limit or manual kill. | Raise the limit, or fix the leak. |
| Exit 1 at start | Missing config or a bad connection. | Read the log and fix the value. |
| Container is created but never runs | Runtime or mount error. | Read the daemon log. |
| `no space left on device` | Disk full. | Prune images, cache, and volumes. |

## 9. Best practices

1. Check the exit code before anything else.
2. Log to stdout.
3. Set a health check.
4. Keep `docker events` open during a change.
5. Reproduce the fault in a scratch container.

## 10. Related topics

- [Logs, exec, copy](../04-containers/03-logs-exec-cp.md)
- [Cleanup and prune](03-cleanup-prune.md)
- [`docker run` flags](../04-containers/02-run-flags.md)

## 11. Check yourself

1. What does exit 137 usually mean?
2. Which command shows the kill reason?
3. Which log holds a failure before the container starts?

<details>
<summary>Answers</summary>

1. `SIGKILL`, often an OOM kill.
2. `docker inspect` with `.State.OOMKilled`.
3. The daemon log, for example `journalctl -u docker`.

</details>

## 12. Quick reference

```bash
docker ps -a
docker logs --tail=100 c
docker inspect c --format '{{.State.ExitCode}} {{.State.OOMKilled}}'
docker events --since 10m
sudo journalctl -u docker -n 100
```
