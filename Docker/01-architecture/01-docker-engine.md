---
title: Docker Engine
section: 01-architecture
level: Beginner
docker_version: "28.0"
tags: [docker, architecture, engine]
status: draft
---

# Docker Engine

## 1. Summary

Docker Engine has three parts: the daemon (`dockerd`), a REST API, and the CLI. The daemon manages images, containers, networks, and volumes. It calls `containerd` for container work.

## 2. Why it matters

Almost every fault message starts at one of these parts. A stopped daemon, a blocked socket, or a failed `containerd` gives a different error. You must know which part failed before you fix it.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **`dockerd`** | The daemon process. |
| **REST API** | The HTTP interface the client uses. |
| **`containerd`** | The runtime that pulls images and manages containers. |
| **`runc`** | The tool that creates the container process. |
| **Storage driver** | The component that stores layers, for example `overlay2`. |

## 4. How it works

1. The daemon listens on a socket or a TLS port.
2. It stores metadata in `/var/lib/docker`.
3. It sends container jobs to `containerd` over a gRPC socket.
4. It sets up networks with `iptables` and bridge devices.
5. It reports state from the runtime back to the client.

The daemon exposes the same API to every client. Tools such as Compose, BuildKit, and Portainer use that API.

> **NOTE:** The daemon runs as root by default. Rootless mode runs it as a normal user and needs no root group.

## 5. Diagrams

```mermaid
flowchart TD
  CLI[docker CLI] --> API[REST API]
  API --> DD[dockerd]
  DD --> CD[containerd]
  CD --> RC[runc]
  RC --> P[Process]
```

The diagram shows the call path from the CLI to a process.

```mermaid
sequenceDiagram
  participant C as CLI
  participant D as dockerd
  participant N as containerd
  C->>D: POST /containers/create
  D->>N: Create task
  N-->>D: Task ID
  D-->>C: 201 Created
```

The sequence shows one container creation.

## 6. Example

```bash
docker info --format '{{.ServerVersion}} {{.Driver}} {{.DockerRootDir}}'
```

Expected output:

```
28.0.0 overlay2 /var/lib/docker
```

## 7. Procedure

1. Do this: check the daemon status.
   ```bash
   sudo systemctl status docker
   ```
2. Do this: read the daemon log.
   ```bash
   sudo journalctl -u docker --since "10 min ago" --no-pager
   ```
3. Do this: check the runtime socket.
   ```bash
   ls -l /run/containerd/containerd.sock
   ```
4. Do this: restart the daemon **(changes the host)**.
   ```bash
   sudo systemctl restart docker
   ```
   Containers with `--restart` policies start again. Containers without one stay stopped.
5. Do this: confirm the version.
   ```bash
   docker version
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| `Cannot connect to the Docker daemon` | Daemon is down or the socket path is wrong. | Check the unit and the `DOCKER_HOST` value. |
| Containers stop after a restart | No restart policy. | Add `--restart unless-stopped`. |
| `failed to start daemon: ... address already in use` | Another daemon instance holds the socket. | Stop the other instance, or change `-H`. |
| Disk fills under `/var/lib/docker` | Images, layers, and volumes. | Run `docker system df` and prune. |

## 9. Best practices

1. Keep `/var/lib/docker` on a dedicated disk.
2. Set `log-opts` to limit log size.
3. Use systemd unit drop-ins for daemon flags, not `dockerd` in a shell.
4. Back up `/etc/docker/daemon.json` and the volumes you need.
5. Monitor the daemon with `docker events` or the API.

## 10. Related topics

- [`containerd` and `runc`](02-containerd-runc.md)
- [Daemon configuration](../08-operations/04-daemon-configuration.md)
- [`tmpfs` and storage drivers](../05-storage/03-tmpfs-storage-drivers.md)

## 11. Check yourself

1. Which process is the daemon?
2. Which directory holds images, containers, and volumes?
3. Which component actually starts the process?
4. Which command shows the storage driver?

<details>
<summary>Answers</summary>

1. `dockerd`.
2. `/var/lib/docker`, unless you change `data-root`.
3. `runc`, called by `containerd`.
4. `docker info`.

</details>

## 12. Quick reference

```bash
sudo systemctl status docker
sudo systemctl restart docker
sudo journalctl -u docker -f
docker info
docker info --format '{{.Driver}}'
docker events --filter type=container
```
