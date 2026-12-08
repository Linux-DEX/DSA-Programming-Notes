---
title: Glossary
section: reference
level: Beginner
docker_version: "28.0"
tags: [docker, glossary]
status: draft
---

# Glossary

One meaning per term. Terms are in alphabetical order inside each table.

## A–C

| Term | Meaning |
|------|---------|
| **Anonymous volume** | A volume that Docker names with a random ID. |
| **Base image** | The image named by the `FROM` instruction. |
| **Bind mount** | A host path that appears inside the container. |
| **Bridge network** | The private network that connects containers on one host. |
| **Build cache** | Stored layers that BuildKit reuses for the same instruction. |
| **Build context** | The files that `docker build` sends to the builder. |
| **BuildKit** | The default image builder in Docker Engine 23 and later. |
| **`buildx`** | The CLI plugin for BuildKit builds. |
| **`cgroups`** | The kernel feature that limits CPU, memory, and I/O. |
| **`containerd`** | The container runtime that pulls images and runs containers. |
| **Container** | One running process with its own filesystem, network, and limits. |
| **Compose** | A tool that starts a group of containers from one YAML file. |
| **Content-addressable** | Stored and named by the hash of its content. |

## D–H

| Term | Meaning |
|------|---------|
| **Daemon** | The `dockerd` process that owns images, networks, and volumes. |
| **Digest** | The `sha256:` hash that identifies one image version. |
| **Docker Desktop** | The Docker package for macOS and Windows with a Linux VM. |
| **Dockerfile** | The text file with the image build instructions. |
| **Dangling image** | An image with no tag, shown as `<none>`. |
| **Entrypoint** | The program that starts when the container starts. |
| **Ephemeral** | Lost when the container is removed. |
| **Health check** | A command that tests if the container is ready. |
| **Host network** | A network mode that shares the host network stack. |

## I–N

| Term | Meaning |
|------|---------|
| **Image** | A read-only template with layers and metadata. |
| **Image ID** | The hash of the image config. |
| **`iptables`** | The packet filter that Docker uses for published ports. |
| **Layer** | One immutable filesystem change in an image. |
| **Manifest** | The list of layers and the config for one image. |
| **Manifest list** | A set of images for several platforms under one tag. |
| **Mount** | A filesystem attached to a container path. |
| **Named volume** | A volume with a name that you choose. |
| **Namespace** | A kernel feature that isolates processes, mounts, and network. |

## O–R

| Term | Meaning |
|------|---------|
| **OCI** | The Open Container Initiative, the image and runtime standard. |
| **Overlay network** | A network that spans several hosts, used by Swarm. |
| **Overlay2** | The default storage driver on Linux. |
| **Port publishing** | A mapping from a host port to a container port. |
| **Pull** | Download an image from a registry. |
| **Push** | Upload an image to a registry. |
| **Registry** | A server that stores and serves images. |
| **Repository** | One image name with many tags in a registry. |
| **Restart policy** | The rule for restarting a container after it stops. |
| **`runc`** | The low-level tool that creates the container process. |

## S–Z

| Term | Meaning |
|------|---------|
| **Scratch** | The empty image, used as a base for static binaries. |
| **Service** | A Swarm unit that keeps a number of tasks running. |
| **Squash** | Combine image layers, usually to shrink an image. |
| **Storage driver** | The component that stores layers, for example `overlay2`. |
| **Tag** | A human-readable label for an image version, for example `1.27`. |
| **Task** | One container that Swarm schedules. |
| **Volume** | Storage that Docker manages and keeps after the container stops. |
| **Watchtower** | A tool that updates running containers when a new image appears. |

## Style rules

- Write `docker` commands in code style.
- Write image names as `name:tag`, for example `nginx:1.27`.
- Say "container" for a running process. Say "image" for the template.
- Say "publish a port" for the host mapping. Say "expose" only for the Dockerfile instruction.
