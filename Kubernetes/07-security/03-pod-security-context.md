---
title: Pod security and security context
section: 07-security
level: Intermediate
k8s_version: 1.31
tags: [kubernetes, security, podsecurity, securitycontext]
status: draft
---

# Pod security and security context

## 1. Summary

A `securityContext` sets the user, the group, and the kernel capabilities of a container. Pod Security Standards define three levels of pod restrictions. The `PodSecurity` admission plugin enforces a level on a namespace.

## 2. Why it matters

A container that runs as root can damage the node. A privileged container can reach the host. The security context and the namespace label remove most of that risk. They also satisfy many audit requirements.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **`runAsUser`** | The numeric user ID for the process. |
| **`runAsNonRoot`** | A rule that blocks user ID 0. |
| **`readOnlyRootFilesystem`** | A read-only container root. |
| **Capability** | A split part of the root power, for example `NET_ADMIN`. |
| **`seccompProfile`** | A syscall filter profile. |
| **Pod Security Standards** | `privileged`, `baseline`, and `restricted` levels. |
| **`allowPrivilegeEscalation`** | A flag that permits gaining more privilege. |

## 4. How it works

The `securityContext` exists at the pod level and at the container level. The container value wins when both are set.

The kubelet passes the user ID to the runtime. The runtime starts the process as that user inside the container.

`runAsNonRoot: true` makes the kubelet check the image user at start. If the image user is root or unknown, the container does not start.

The `PodSecurity` admission plugin reads the labels `pod-security.kubernetes.io/enforce`, `audit`, and `warn`. It compares each new pod with the level and rejects or reports a mismatch.

> **WARNING:** A privileged container has full access to the node. Do not allow it in an application namespace.

> **NOTE:** The `PodSecurity` plugin replaces the older `PodSecurityPolicy`, which is removed. Check the version before you use PSP examples from older sources.

## 5. Diagrams

```mermaid
flowchart TD
  NS[Namespace label] --> PS[PodSecurity admission]
  POD[Pod create] --> PS
  PS -->|Allowed| K[Kubelet]
  PS -->|Rejected| ERR[403 error]
  K --> SC[Apply securityContext]
```

The diagram shows the admission check before the kubelet starts a pod.

```mermaid
sequenceDiagram
  participant U as kubectl
  participant A as API server
  participant PS as PodSecurity
  U->>A: Create pod as root
  A->>PS: Check namespace level
  PS-->>A: Violation
  A-->>U: 403 Forbidden
```

The sequence shows a rejected pod in a `restricted` namespace.

## 6. Example

```yaml
apiVersion: v1
kind: Namespace
metadata:
  name: apps
  labels:
    pod-security.kubernetes.io/enforce: restricted   # Reject non-compliant pods
    pod-security.kubernetes.io/audit: restricted     # Log violations
---
apiVersion: v1
kind: Pod
metadata:
  name: api
  namespace: apps
spec:
  securityContext:
    runAsNonRoot: true          # Block user ID 0
    runAsUser: 10001            # Numeric user
    runAsGroup: 10001
    fsGroup: 10001              # Group for volume files
    seccompProfile:
      type: RuntimeDefault      # Use the runtime default filter
  containers:
    - name: api
      image: ghcr.io/example/api:1.0
      securityContext:
        allowPrivilegeEscalation: false   # No setuid escalation
        readOnlyRootFilesystem: true      # Read-only root
        capabilities:
          drop: ["ALL"]                   # Remove every capability
      volumeMounts:
        - name: tmp
          mountPath: /tmp       # Writable path for the app
  volumes:
    - name: tmp
      emptyDir: {}
```

## 7. Procedure

1. Do this: label a namespace (changes the cluster).
   ```bash
   kubectl label namespace apps pod-security.kubernetes.io/enforce=restricted --overwrite
   ```
   Expected output:
   ```
   namespace/apps labeled
   ```
2. Do this: try a pod that runs as root (changes the cluster).
   ```bash
   kubectl run rooty --image=nginx:1.27 -n apps
   ```
   Expected output:
   ```
   Error from server (Forbidden): pods "rooty" is forbidden: violates PodSecurity "restricted:latest": allowPrivilegeEscalation != false ...
   ```
3. Do this: apply the compliant pod (changes the cluster).
   ```bash
   kubectl apply -f pod.yaml
   ```
4. Do this: check the user inside the container.
   ```bash
   kubectl exec -n apps api -- id
   ```
   Expected output: `uid=10001 gid=10001`.
5. Do this: review warnings in audit mode.
   ```bash
   kubectl get events -n apps --field-selector reason=FailedCreate
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| `403` at creation | The namespace level rejects the pod | Fix the `securityContext` or lower the level. |
| `container has runAsNonRoot and image will run as root` | The image sets a root user | Set a numeric `runAsUser`. |
| App cannot write files | The root file system is read-only | Mount an `emptyDir` at the writable path. |
| Pod cannot bind a port below 1024 | No `NET_BIND_SERVICE` capability | Use a higher port or add the capability. |
| Volume files have the wrong owner | No `fsGroup` | Set `fsGroup`. |

## 9. Best practices

1. Use the `restricted` level for application namespaces.
2. Set `runAsNonRoot` and a numeric user.
3. Drop all capabilities and add only what is needed.
4. Enable `RuntimeDefault` seccomp on every pod.
5. Start in `warn` mode before you enforce a level.

## 10. Related topics

- [ServiceAccounts](02-serviceaccounts.md)
- [Admission and supply chain](04-admission-secrets-supply-chain.md)
- [Volumes](../05-storage/01-volumes.md)
- [Container basics](../00-overview/02-container-basics.md)

## 11. Check yourself

1. Which field blocks user ID 0?
2. Which level is the strictest standard?
3. Which plugin enforces the level?
4. What does `readOnlyRootFilesystem` block?
5. Which field sets the group owner of volume files?

<details>
<summary>Answers</summary>

1. `runAsNonRoot`.
2. `restricted`.
3. The `PodSecurity` admission plugin.
4. Writes to the container root file system.
5. `fsGroup`.

</details>

## 12. Quick reference

```bash
kubectl label ns apps pod-security.kubernetes.io/enforce=baseline
kubectl get ns apps -o jsonpath='{.metadata.labels}'
kubectl exec p -- id                      # User in the container
kubectl auth can-i use podsecuritypolicy  # Not a valid check in 1.25+
kubectl get pod p -o jsonpath='{.spec.securityContext}'
```

| Standard | Allows |
|----------|--------|
| `privileged` | Everything |
| `baseline` | No host namespaces, no privileged mode |
| `restricted` | Non-root, no escalation, dropped capabilities, seccomp |
