---
title: Install and CLI
section: 00-overview
level: Beginner
docker_version: "28.0"
tags: [docker, overview, cli, install]
status: draft
---

# Install and CLI

## 1. Summary

Docker has two parts: a client (`docker`) and a daemon (`dockerd`). The client sends commands to the daemon. On Linux the daemon listens on a Unix socket. On macOS and Windows, Docker Desktop starts a Linux virtual machine and runs the daemon inside it.

## 2. Why it matters

The same client talks to a local or a remote daemon. A wrong context or a socket permission fault stops all work. You must know where the daemon runs and who can reach it.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **Client** | The `docker` binary that you type. |
| **Daemon** | The `dockerd` process that runs containers. |
| **Socket** | The file `/var/run/docker.sock` for local access. |
| **Context** | A named client configuration with a daemon endpoint. |
| **`docker` group** | The Linux group that can use the socket without `sudo`. |
| **Docker Desktop** | The packaging for macOS and Windows with a Linux VM. |

## 4. How it works

The client reads `~/.docker/config.json` and the active context. It sends an HTTP request to the socket or to the TCP endpoint. The daemon does the work and returns JSON. The client formats the output.

On Linux the socket is owned by `root:docker` with mode `0660`. A user in the `docker` group can use it. Membership in that group is equivalent to root access on the host.

> **NOTE:** Docker Desktop uses a virtual machine on macOS and Windows. Bind mount performance and file ownership differ from Linux. Test performance-sensitive mounts on the target platform.

## 5. Diagrams

```mermaid
flowchart TD
  U[Terminal] --> CL[docker client]
  CL --> SK[Unix socket]
  SK --> DD[dockerd]
  DD --> CT[Containers]
```

The diagram shows the local path from a command to a container.

```mermaid
sequenceDiagram
  participant C as Client
  participant D as Daemon
  C->>D: GET /v1.47/containers/json
  D-->>C: 200 JSON
  C-->>C: Print table
```

The sequence shows one API call over the socket.

## 6. Example

```bash
docker context ls
docker context create remote --docker host=ssh://user@build-host
docker context use remote
docker ps
```

## 7. Procedure

1. Do this: check the client.
   ```bash
   docker --version
   ```
2. Do this: check the daemon.
   ```bash
   docker info
   ```
   Expected: a `Server Version` line.
3. Do this: list the contexts.
   ```bash
   docker context ls
   ```
4. Do this: add your user to the `docker` group **(changes the host)**.
   ```bash
   sudo usermod -aG docker $USER
   ```
   Then sign out and sign in again.
5. Do this: confirm the socket permissions.
   ```bash
   ls -l /var/run/docker.sock
   ```
6. Do this: run a test container **(changes the host)**.
   ```bash
   docker run --rm hello-world
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| `permission denied` on the socket | The user is not in the `docker` group. | Add the group, then sign in again. |
| `Cannot connect to the Docker daemon` | The daemon is stopped. | `sudo systemctl start docker`. |
| Client and server versions differ a lot | Old client against a new daemon. | Install a matching client. |
| Desktop is slow with bind mounts | File sharing across the VM boundary. | Use a named volume for hot paths. |
| `docker` works with `sudo` only | Group change not applied to the session. | Start a new login shell. |

## 9. Best practices

1. Use a context per cluster or host. Do not edit kubeconfig-style files by hand.
2. Prefer rootless mode or a dedicated build host over group membership on shared machines.
3. Keep the client and the daemon on the same major version.
4. Use `--context` for one-off commands instead of switching globally.
5. Use SSH contexts for remote daemons. Do not expose TCP without TLS.

## 10. Related topics

- [Docker Engine](../01-architecture/01-docker-engine.md)
- [Daemon configuration](../08-operations/04-daemon-configuration.md)
- [`docker` CLI essentials](../08-operations/01-cli-essentials.md)
- [`docker` CLI reference](../cheatsheets/docker-cli.md)

## 11. Check yourself

1. Which file is the local daemon endpoint?
2. Which command shows the daemon version?
3. Which group gives socket access without `sudo`?
4. Which flag uses another context for one command?

<details>
<summary>Answers</summary>

1. `/var/run/docker.sock`.
2. `docker info` or `docker version`.
3. The `docker` group.
4. `--context`.

</details>

## 12. Quick reference

```bash
docker --version                 # Client
docker version                   # Client and server
docker info                      # Daemon detail
docker context ls                # Contexts
docker --context remote ps       # One-off context
ls -l /var/run/docker.sock       # Socket permissions
```
