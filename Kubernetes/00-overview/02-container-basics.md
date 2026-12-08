---
title: Container basics
section: 00-overview
level: Beginner
k8s_version: 1.31
tags: [kubernetes, containers, docker, images]
status: draft
---

# Container basics

## 1. Summary

A container is a process with its own file system, network, and limits. It starts from an image. Containers share the host kernel, so they start fast and use few resources.

## 2. Why it matters

Containers make the runtime the same on a laptop and on a server. Kubernetes schedules containers, not virtual machines. You must know images, layers, and the runtime to debug pods. Most pod faults start with the image or the process.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **Image** | A read-only package of files and metadata. |
| **Container** | A running process that starts from an image. |
| **Layer** | A read-only file system difference in an image. |
| **Registry** | A server that stores and serves images. |
| **Tag** | A label for an image version, for example `1.27`. |
| **Digest** | A content hash that identifies one exact image. |
| **Runtime** | The software that starts containers, for example `containerd`. |

## 4. How it works

A build command reads a `Dockerfile` and creates image layers. Each command adds one layer. The registry stores the layers.

The runtime pulls the image to the node. It unpacks the layers and starts the process from the entrypoint. A writable layer sits on top of the read-only layers.

The container has its own network namespace and its own process tree. It shares the kernel with the host.

> **NOTE:** Kubernetes uses the Container Runtime Interface (CRI). Docker is not a CRI runtime in current versions. Do not use the Docker socket inside a pod.

## 5. Diagrams

```mermaid
flowchart TD
  DF[Dockerfile] --> IMG[Image layers]
  IMG --> REG[Registry]
  REG --> NODE[Node image cache]
  NODE --> C1[Container process]
  C1 --> VOL[Writable layer]
```

The diagram shows the path from a `Dockerfile` to a running container.

```mermaid
sequenceDiagram
  participant K as Kubelet
  participant R as Runtime
  participant Reg as Registry
  participant C as Container
  K->>R: Pull image
  R->>Reg: Request layers
  Reg-->>R: Layers
  R->>C: Start process
  C-->>K: Status
```

The sequence shows when the node pulls the image.

## 6. Example

```dockerfile
# Start from a small base image
FROM python:3.12-slim

# Set the work directory
WORKDIR /app

# Copy the dependency list first to reuse the layer cache
COPY requirements.txt .

# Install dependencies
RUN pip install --no-cache-dir -r requirements.txt

# Copy the application code
COPY app.py .

# Run as a non-root user
USER 10001

# Start the process
CMD ["python", "app.py"]
```

Build and push the image:

```bash
docker build -t registry.example.com/demo/app:1.0 .
docker push registry.example.com/demo/app:1.0
```

## 7. Procedure

1. Do this: build the image.
   ```bash
   docker build -t demo/app:1.0 .
   ```
2. Do this: run the image locally.
   ```bash
   docker run --rm -p 8080:8080 demo/app:1.0
   ```
   Expected output: the application log lines.
3. Do this: inspect the layers.
   ```bash
   docker history demo/app:1.0
   ```
4. Do this: tag and push the image to your registry.
   ```bash
   docker tag demo/app:1.0 registry.example.com/demo/app:1.0
   docker push registry.example.com/demo/app:1.0
   ```
5. Do this: check that the node can pull the image.
   ```bash
   kubectl run pull-test --image=registry.example.com/demo/app:1.0 --restart=Never
   ```
   Expected output after a few seconds:
   ```
   NAME        READY   STATUS    RESTARTS   AGE
   pull-test   1/1     Running   0          20s
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| `ImagePullBackOff` | Wrong image name or tag | Run `kubectl describe pod` and read the event. |
| `ErrImagePull` with 401 | Registry needs credentials | Create an image pull `Secret` and reference it. |
| `CrashLoopBackOff` | The process exits at start | Read `kubectl logs` and test the image locally. |
| Container runs as root | The image has no `USER` line | Set a numeric `runAsUser` in the pod spec. |
| Large image, slow start | Too many layers or a large base | Use a small base image and a multi-stage build. |

## 9. Best practices

1. Use a fixed tag or a digest, not `latest`.
2. Use a small base image.
3. Run the process as a non-root user.
4. Put the dependency copy before the code copy to use the layer cache.
5. Scan the image for vulnerabilities before you push it.

## 10. Related topics

- [What is Kubernetes](01-what-is-kubernetes.md)
- [Cluster big picture](03-cluster-big-picture.md)
- [Pods](../02-workloads/01-pods.md)
- [Worker node components](../01-architecture/06-worker-node-components.md)

## 11. Check yourself

1. What creates a container?
2. Why does the order of `COPY` lines matter?
3. What is the difference between a tag and a digest?
4. Which component pulls the image to a node?
5. Why must a container process run in the foreground?

<details>
<summary>Answers</summary>

1. An image.
2. A change to an early layer invalidates all later layers.
3. A tag can move; a digest identifies one exact image.
4. The container runtime, controlled by the kubelet.
5. When the main process exits, the container stops.

</details>

## 12. Quick reference

```bash
docker build -t app:1.0 .        # Build an image
docker run --rm -p 8080:8080 app:1.0  # Run an image
docker images                    # List local images
docker inspect app:1.0           # Show image metadata
docker history app:1.0           # Show layers
```

| Pod field | Meaning |
|-----------|---------|
| `image` | Image name and tag |
| `imagePullPolicy` | `Always`, `IfNotPresent`, or `Never` |
| `command` | Overrides the entrypoint |
| `args` | Overrides the command arguments |
| `imagePullSecrets` | List of `Secret` names for the registry |
