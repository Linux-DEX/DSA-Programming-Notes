---
title: Docker Notes
section: index
level: Beginner
docker_version: "28.0"
tags: [docker, containers, index]
status: draft
---

# Docker Notes

Study notes for Docker. Each note uses ASD-STE100 (Simplified Technical English). Each note has Mermaid diagrams, a Dockerfile or Compose example, and `docker` procedures.

All notes target Docker Engine **28.0** with BuildKit and Compose v2 unless a note says something else. Test every Dockerfile and every command on a scratch host before you use it in production.

## Study order

Read the sections in order. Each section builds on the section before it.

| Order | Section | What you learn |
|-------|---------|----------------|
| 1 | `00-overview` | What Docker is, containers against virtual machines, the CLI |
| 2 | `01-architecture` | Engine, daemon, `containerd`, `runc`, images, layers, registries |
| 3 | `02-building` | Dockerfile, build context, multi-stage builds, BuildKit cache |
| 4 | `03-images` | Image commands, tags, digests, push and pull |
| 5 | `04-containers` | Container lifecycle, `run` flags, logs, limits, health checks |
| 6 | `05-storage` | Volumes, bind mounts, `tmpfs`, storage drivers |
| 7 | `06-networking` | Network drivers, bridge, ports, DNS, overlay |
| 8 | `07-compose` | `compose.yaml`, commands, variables, profiles, dependencies |
| 9 | `08-operations` | CLI, troubleshooting, cleanup, daemon configuration |
| 10 | `09-ecosystem` | Registries, image security, Swarm, alternatives |

Read `cheatsheets/` and `glossary.md` at the same time as the sections.

## 00-overview

- [What is Docker](00-overview/01-what-is-docker.md)
- [Containers and virtual machines](00-overview/02-containers-vs-vms.md)
- [Install and CLI](00-overview/03-install-and-cli.md)

## 01-architecture

- [Docker Engine](01-architecture/01-docker-engine.md)
- [`containerd` and `runc`](01-architecture/02-containerd-runc.md)
- [Images and layers](01-architecture/03-images-and-layers.md)

## 02-building

- [Dockerfile basics](02-building/01-dockerfile-basics.md)
- [Build context and `.dockerignore`](02-building/02-build-context-dockerignore.md)
- [Multi-stage builds](02-building/03-multi-stage-builds.md)

## 03-images

- [Image commands, tags and digests](03-images/01-image-management.md)
- [Push and pull](03-images/02-push-pull.md)

## 04-containers

- [Container lifecycle](04-containers/01-container-lifecycle.md)
- [`docker run` flags](04-containers/02-run-flags.md)
- [Logs, exec, copy](04-containers/03-logs-exec-cp.md)
- [Resource limits](04-containers/04-resource-limits.md)
- [Health checks and restart policies](04-containers/05-healthchecks-restart.md)

## 05-storage

- [Volumes](05-storage/01-volumes.md)
- [Bind mounts](05-storage/02-bind-mounts.md)
- [`tmpfs` and storage drivers](05-storage/03-tmpfs-storage-drivers.md)

## 06-networking

- [Network drivers](06-networking/01-network-drivers.md)
- [Bridge and port publishing](06-networking/02-bridge-port-publishing.md)
- [DNS and service discovery](06-networking/03-dns.md)
- [Host, none, overlay, macvlan](06-networking/04-host-none-overlay.md)

## 07-compose

- [`compose.yaml`](07-compose/01-compose-file.md)
- [Compose commands](07-compose/02-compose-commands.md)
- [Variables and profiles](07-compose/03-env-and-profiles.md)
- [Dependencies and health checks](07-compose/04-dependencies-healthchecks.md)

## 08-operations

- [`docker` CLI essentials](08-operations/01-cli-essentials.md)
- [Troubleshooting](08-operations/02-troubleshooting.md)
- [Cleanup and prune](08-operations/03-cleanup-prune.md)
- [Daemon configuration](08-operations/04-daemon-configuration.md)

## 09-ecosystem

- [Registries and Harbor](09-ecosystem/01-registries-harbor.md)
- [Image security and scanning](09-ecosystem/02-image-security-scanning.md)
- [Swarm and alternatives](09-ecosystem/03-swarm-alternatives.md)

## Practice

- [Lab 01: first image](labs/lab-01-first-image.md)

## Reference

- [`docker` CLI cheat sheet](cheatsheets/docker-cli.md)
- [Dockerfile snippets](cheatsheets/dockerfile-snippets.md)
- [Legacy quick command sheet](Docker-cheat-sheet.md)
- [Glossary](glossary.md)
- [Note template](templates/note-template.md)

## Dependencies

These notes use the tools below.

| Tool | Use |
|------|-----|
| `docker` | Engine CLI, 28.0 |
| `docker compose` | Compose v2 plugin |
| `buildx` | BuildKit builds, multi-platform images |
| `skopeo` | Image copy and inspect without a daemon |
| `trivy` | Image scan for vulnerabilities |
| `kind` | Local Kubernetes, see `../Kubernetes/` |

Install Docker Engine or Docker Desktop before you start the labs. On Linux, add your user to the `docker` group, or use `sudo`.
