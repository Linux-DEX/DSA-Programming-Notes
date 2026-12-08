---
title: API server
section: 01-architecture
level: Intermediate
k8s_version: 1.31
tags: [kubernetes, architecture, api]
status: draft
---

# API server

## 1. Summary

The API server (`kube-apiserver`) is the front door of the cluster. It receives REST requests, checks them, and stores objects in `etcd`. Every component and every user talks to the cluster through this server.

## 2. Why it matters

All control plane traffic passes through the API server. If it is slow, every controller is slow. If it rejects a request, nothing else can fix that. Most "permission denied" and "invalid manifest" errors come from this layer.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **Request pipeline** | The ordered checks that each request passes. |
| **Authentication** | The step that identifies the caller. |
| **Authorization** | The step that decides if the caller may act. |
| **Admission** | The step that can change or reject an object. |
| **Watch** | A long request that streams object changes. |
| **Resource version** | A marker for the state of an object in `etcd`. |
| **Aggregation layer** | A proxy for extra API servers. |

## 4. How it works

A request passes through these steps in order: authentication, authorization, admission, validation, and storage.

Authentication reads the client certificate, the bearer token, or the service account token. It returns a user name and groups.

Authorization checks RBAC rules. A denied request returns `403 Forbidden`.

Admission plugins run next. A mutating plugin can change the object; a validating plugin can reject it.

The server validates the schema and the field values. Then it writes the object to `etcd` and returns the result.

Controllers and kubelets use `watch` requests. The server streams change events and keeps the connection open. This is how the cluster reacts quickly without polling.

> **NOTE:** The API server is stateless. It keeps state in `etcd`, so you can run several API servers behind one load balancer.

## 5. Diagrams

```mermaid
flowchart TD
  REQ[Request] --> AUTHN[Authentication]
  AUTHN --> AUTHZ[Authorization]
  AUTHZ --> MUT[Mutating admission]
  MUT --> VAL[Validating admission]
  VAL --> ETCD[(etcd write)]
  ETCD --> RES[Response]
```

The diagram shows the order of the request checks.

```mermaid
sequenceDiagram
  participant K as kubectl
  participant A as API server
  participant E as etcd
  participant W as Watcher
  K->>A: POST /api/v1/pods
  A->>A: Authn, authz, admission
  A->>E: Put pod
  E-->>A: OK
  A-->>K: 201 Created
  A->>W: Watch event
```

The sequence shows that watchers receive the event after the write.

## 6. Example

```yaml
apiVersion: v1
kind: Pod
metadata:
  name: demo                 # Name in the namespace
  namespace: default         # Target namespace
  labels:
    app: demo
spec:
  containers:
    - name: web
      image: nginx:1.27
```

A raw request with `curl` shows the same pipeline:

```bash
TOKEN=$(kubectl create token default -n default)   # Short-lived token
curl -k -H "Authorization: Bearer $TOKEN" \
  https://127.0.0.1:6443/api/v1/namespaces/default/pods
```

## 7. Procedure

1. Do this: list the API groups and versions.
   ```bash
   kubectl api-versions | head -5
   ```
   Expected output includes `apps/v1`, `batch/v1`, and `v1`.
2. Do this: check discovery for one resource.
   ```bash
   kubectl api-resources --api-group=apps
   ```
   Expected output includes `deployments`, `replicasets`, `statefulsets`, and `daemonsets`.
3. Do this: run a server-side dry run. This sends the full request without a write.
   ```bash
   kubectl apply -f pod.yaml --dry-run=server
   ```
   Expected output:
   ```
   pod/demo created (server dry run)
   ```
4. Do this: create the pod (changes the cluster).
   ```bash
   kubectl apply -f pod.yaml
   ```
5. Do this: read the audit or the metrics port.
   ```bash
   kubectl get --raw='/metrics' | grep apiserver_request_total | head -3
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| `403 Forbidden` | RBAC denies the verb or resource | Check `kubectl auth can-i`. |
| `401 Unauthorized` | Bad or expired token | Renew the token or the certificate. |
| `422 Unprocessable Entity` | Field value fails validation | Read the message and fix the field. |
| Request takes many seconds | `etcd` latency or large list calls | Add pagination and check `etcd` disks. |
| `413 Request Entity Too Large` | Object exceeds the size limit | Split the object or use a `ConfigMap` for large data. |
| `too many requests` | Client rate limit is too low | Raise `--kube-api-qps` on the client. |

## 9. Best practices

1. Use RBAC and avoid cluster-admin for people.
2. Set `--audit-policy-file` on production clusters.
3. Keep `etcd` latency below 10 ms.
4. Use server-side apply for shared objects.
5. Use `--dry-run=server` before a risky change.

## 10. Related topics

- [Control plane](01-control-plane.md)
- [`etcd`](03-etcd.md)
- [Authentication and RBAC](../07-security/01-authn-authz-rbac.md)
- [Admission and supply chain](../07-security/04-admission-secrets-supply-chain.md)

## 11. Check yourself

1. Which step runs before authorization?
2. Which step can change an object?
3. What does a watch request do?
4. Is the API server stateless?
5. Which status code means a policy denial?

<details>
<summary>Answers</summary>

1. Authentication.
2. A mutating admission plugin.
3. It streams object changes until the client closes it.
4. Yes; it stores state in `etcd`.
5. `403 Forbidden`.

</details>

## 12. Quick reference

```bash
kubectl api-resources                    # All resources
kubectl api-versions                     # All groups
kubectl explain pod.spec                 # Field help
kubectl auth can-i create pods           # Permission check
kubectl apply -f f.yaml --dry-run=server # Validate on the server
kubectl get --raw='/readyz'              # Readiness
```

| Flag | Purpose |
|------|---------|
| `--secure-port` | HTTPS client port, default 6443 |
| `--authorization-mode` | Authz chain, for example `Node,RBAC` |
| `--enable-admission-plugins` | Extra validating plugins |
| `--audit-policy-file` | Audit rules |
| `--etcd-servers` | `etcd` endpoints |
