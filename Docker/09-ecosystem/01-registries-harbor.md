---
title: Registries and Harbor
section: 09-ecosystem
level: Intermediate
docker_version: "28.0"
tags: [docker, ecosystem, registry, harbor]
status: draft
---

# Registries and Harbor

## 1. Summary

A registry stores and serves images over the OCI distribution API. Docker Hub is the public default. Harbor, GitHub Container Registry, and cloud registries add access control, scanning, and replication. Self-hosted registries keep images inside a network.

## 2. Why it matters

The registry is the source of every deployed image. A public registry gives rate limits and supply-chain risk. A private registry gives control and audit, but you must run and secure it.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **Repository** | A name with many tags in a registry. |
| **Catalog** | The list of repositories. |
| **Pull-through cache** | A local mirror of a remote registry. |
| **Robot account** | A machine credential for CI. |
| **Replication** | Copy images between registries. |

## 4. How it works

1. The client resolves the registry from the image reference.
2. It calls `/v2/` and reads the auth challenge.
3. It sends a token or basic credentials.
4. It requests the manifest by tag or digest.
5. It downloads the layers it does not have.

Harbor adds projects, roles, robot accounts, vulnerability scans, and replication on top of that API.

> **NOTE:** An insecure registry needs `insecure-registries` in `daemon.json` on every client. Prefer a proper certificate.

## 5. Diagrams

```mermaid
flowchart TD
  C[docker client] --> R[Registry]
  R --> A[Auth service]
  R --> S[Storage]
  R --> SC[Scanner]
```

The diagram shows the parts of a registry.

```mermaid
sequenceDiagram
  participant C as Client
  participant R as Registry
  C->>R: GET /v2/
  R-->>C: 401 + realm
  C->>R: GET token
  R-->>C: 200 manifest
```

The sequence shows the token flow.

## 6. Example

```bash
docker login harbor.example.com -u robot-ci
docker tag app:1.0 harbor.example.com/team/app:1.0
docker push harbor.example.com/team/app:1.0
docker pull harbor.example.com/team/app@sha256:abc...
```

## 7. Procedure

1. Do this: test the endpoint.
   ```bash
   curl -s https://harbor.example.com/v2/
   ```
   Expected: `401` with a `WWW-Authenticate` header.
2. Do this: sign in **(changes the host)**.
   ```bash
   docker login harbor.example.com
   ```
3. Do this: push an image **(changes the registry)**.
   ```bash
   docker tag app:1.0 harbor.example.com/team/app:1.0
   docker push harbor.example.com/team/app:1.0
   ```
4. Do this: list the tags.
   ```bash
   curl -s -u "$USER" https://harbor.example.com/v2/team/app/tags/list
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| `x509: certificate signed by unknown authority` | Self-signed certificate. | Add the CA to the host trust store. |
| `401 Unauthorized` | Expired robot secret. | Rotate the secret in the registry. |
| `http: server gave HTTP response to HTTPS client` | Plain HTTP registry. | Add `insecure-registries`, or enable TLS. |
| Slow pulls | Remote registry, no cache. | Add a pull-through cache or a mirror. |

## 9. Best practices

1. Use TLS everywhere.
2. Use robot accounts for CI, not user accounts.
3. Keep the last N tags and delete the rest by policy.
4. Enable scanning on push.
5. Replicate to a registry near the cluster.

## 10. Related topics

- [Push and pull](../03-images/02-push-pull.md)
- [Image security and scanning](02-image-security-scanning.md)
- [Daemon configuration](../08-operations/04-daemon-configuration.md)

## 11. Check yourself

1. Which API path shows that a registry speaks the OCI API?
2. Which credential type suits CI?
3. Which key allows a plain HTTP registry?

<details>
<summary>Answers</summary>

1. `/v2/`.
2. A robot account with a scoped token.
3. `insecure-registries` in `daemon.json`.

</details>

## 12. Quick reference

```bash
curl -s https://REG/v2/
docker login REG
docker tag app:1.0 REG/team/app:1.0
docker push REG/team/app:1.0
docker pull REG/team/app@sha256:...
```
