---
title: Container lifecycle
section: 04-containers
level: Beginner
docker_version: "28.0"
tags: [docker, containers, lifecycle]
status: draft
---

# Container lifecycle

## 1. Summary

A container moves through these states: created, running, paused, stopped, and removed. `docker run` does create and start in one step. A stopped container keeps its writable layer until you remove it.

## 2. Why it matters

Most "the container is gone" and "the old code still runs" faults are lifecycle mistakes. You must know which state holds data and which state holds an old image.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **Created** | The container exists but the process has not started. |
| **Running** | PID 1 is active. |
| **Paused** | Processes are frozen with `cgroup` freeze. |
| **Exited** | The process ended with a code. |
| **Removed** | The writable layer and the name are gone. |

## 4. How it works

1. `docker create` writes the config and makes the writable layer.
2. `docker start` asks `containerd` to start the task.
3. `docker pause` freezes the `cgroup`.
4. `docker stop` sends `SIGTERM`, waits 10 seconds, then sends `SIGKILL`.
5. `docker rm` deletes the layer. A volume survives.

> **NOTE:** `docker stop` waits `--time` seconds (default 10). A process that ignores `SIGTERM` is killed and loses in-flight work.

## 5. Diagrams

```mermaid
stateDiagram-v2
  [*] --> Created
  Created --> Running: start
  Running --> Paused: pause
  Paused --> Running: unpause
  Running --> Exited: stop
  Exited --> Running: start
  Exited --> [*]: rm
```

The diagram shows every state and the command that changes it.

```mermaid
sequenceDiagram
  participant U as User
  participant D as Daemon
  U->>D: docker stop web
  D->>D: SIGTERM
  D->>D: Wait 10s
  D->>D: SIGKILL
  D-->>U: Exit code
```

The sequence shows the stop sequence.

## 6. Example

```bash
docker create --name web -p 8080:80 nginx:1.27
docker start web
docker pause web && docker unpause web
docker stop web
docker start web
docker rm web
```

## 7. Procedure

1. Do this: create without starting.
   ```bash
   docker create --name demo alpine:3.20 echo hi
   docker ps -a --filter name=demo
   ```
2. Do this: start it **(changes the host)**.
   ```bash
   docker start -a demo
   ```
   Expected: `hi`, then the container exits.
3. Do this: check the exit code.
   ```bash
   docker inspect demo --format '{{.State.ExitCode}}'
   ```
4. Do this: remove it **(changes the host)**.
   ```bash
   docker rm demo
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| `name is already in use` | An old container holds the name. | `docker rm` it, or use `--rm`. |
| Container restarts in a loop | The process exits with an error. | Read `docker logs` and fix the command. |
| Data is gone after `rm` | The data was in the writable layer. | Use a volume. |
| Stop takes 10 seconds | The app ignores `SIGTERM`. | Handle the signal, or set `--stop-timeout`. |

## 9. Best practices

1. Use `--rm` for one-off containers.
2. Handle `SIGTERM` in the app.
3. Name long-running containers.
4. Set `--stop-timeout` for slow drains.
5. Do not pause containers in production.

## 10. Related topics

- [`docker run` flags](02-run-flags.md)
- [Health checks and restart policies](05-healthchecks-restart.md)
- [Volumes](../05-storage/01-volumes.md)

## 11. Check yourself

1. Which command does create and start together?
2. Which signal does `docker stop` send first?
3. Which state keeps the writable layer?
4. Which command removes a stopped container?

<details>
<summary>Answers</summary>

1. `docker run`.
2. `SIGTERM`.
3. Exited.
4. `docker rm`.

</details>

## 12. Quick reference

```bash
docker create --name c IMG
docker start c
docker stop c
docker pause c / docker unpause c
docker rm c
docker ps -a
```
