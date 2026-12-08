---
title: What is Docker
section: 00-overview
level: Beginner
docker_version: "28.0"
tags: [docker, overview, containers]
status: draft
---

# What is Docker

## 1. Summary

Docker builds, ships, and runs containers. A container is one process with its own filesystem, network, and resource limits. The process shares the host kernel. Docker packages an application with its dependencies into an image. The image runs the same way on a laptop, a test host, and a production node.

## 2. Why it matters

An application depends on a runtime, libraries, and configuration. These differences cause the "it works on my machine" fault. An image removes the difference. The same image starts the same process everywhere.

Docker also gives a common workflow. Build once. Push to a registry. Pull and run anywhere.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **Image** | A read-only template with layers and metadata. |
| **Container** | One running process from an image. |
| **Dockerfile** | The text file with the build instructions. |
| **Registry** | A server that stores and serves images. |
| **Daemon** | The `dockerd` process that does the work. |
| **Volume** | Storage that Docker manages and keeps. |
| **Layer** | One immutable filesystem change in an image. |

## 4. How it works

1. The client sends a command to the daemon over a Unix socket.
2. The daemon pulls the image layers that are not present.
3. The daemon asks `containerd` to create the container.
4. `containerd` asks `runc` to start the process.
5. `runc` sets up namespaces and `cgroups`, then starts the process.

The image layers are read-only. The container adds one thin writable layer on top. When the container is removed, the writable layer is lost. Data that must stay lives in a volume.

> **NOTE:** A container is not a small virtual machine. There is no second kernel. The isolation comes from Linux namespaces and `cgroups`.

## 5. Diagrams

```mermaid
flowchart TD
  DF[Dockerfile] --> IMG[Image]
  IMG --> REG[Registry]
  REG --> RUN[Container]
  RUN --> VOL[Volume]
```

The diagram shows the path from source file to running data.

```mermaid
sequenceDiagram
  participant C as Client
  participant D as Daemon
  participant R as Registry
  C->>D: docker run nginx
  D->>R: Pull layers
  R-->>D: Layers
  D-->>C: Container ID
```

The sequence shows a first run with a pull.

## 6. Example

```dockerfile
FROM python:3.12-slim
WORKDIR /app
COPY requirements.txt .
RUN pip install --no-cache-dir -r requirements.txt
COPY . .
CMD ["python", "app.py"]
```

```bash
docker build -t demo:1.0 .
docker run --rm -p 8000:8000 demo:1.0
```

## 7. Procedure

1. Do this: check the installation.
   ```bash
   docker version
   ```
2. Do this: run a test container **(changes the host)**.
   ```bash
   docker run --rm hello-world
   ```
   Expected: a "Hello from Docker!" message.
3. Do this: list the running containers.
   ```bash
   docker ps
   ```
4. Do this: run a web server in the background **(changes the host)**.
   ```bash
   docker run -d --name web -p 8080:80 nginx:1.27
   ```
5. Do this: test it.
   ```bash
   curl -I http://127.0.0.1:8080
   ```
6. Do this: stop and remove it **(changes the host)**.
   ```bash
   docker rm -f web
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| `command not found: docker` | Docker is not installed or not on `PATH`. | Install Docker Engine or Docker Desktop. |
| `Cannot connect to the Docker daemon` | The daemon is not running. | Start it: `sudo systemctl start docker`. |
| Container exits at once | The main process ended. | Run `docker logs <name>` and fix the command. |
| Data is lost after `rm` | The data was in the writable layer. | Use a volume. |

## 9. Best practices

1. Build one image per service.
2. Pin base image tags.
3. Keep images small. Use a minimal base.
4. Store data in volumes, not in the container.
5. Put the image in version control as a Dockerfile, not a tarball.
6. Use Compose for multi-container development.

## 10. Related topics

- [Containers and virtual machines](02-containers-vs-vms.md)
- [Install and CLI](03-install-and-cli.md)
- [Docker Engine](../01-architecture/01-docker-engine.md)
- [Images and layers](../01-architecture/03-images-and-layers.md)

## 11. Check yourself

1. What is the difference between an image and a container?
2. Which process starts a container on the host?
3. Where does data live when it must survive a container removal?
4. Which command shows the client and the server version?

<details>
<summary>Answers</summary>

1. An image is a read-only template. A container is one running process from that image.
2. `runc`, started by `containerd`, on request from the daemon.
3. In a volume, or in a bind mount.
4. `docker version`.

</details>

## 12. Quick reference

```bash
docker version                  # Client and server
docker run --rm hello-world     # Smoke test
docker run -d -p 8080:80 nginx:1.27
docker ps                       # Running containers
docker logs NAME                # Output
docker rm -f NAME               # Stop and remove
docker system df                # Disk use
```
