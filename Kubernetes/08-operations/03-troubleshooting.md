---
title: Troubleshooting
section: 08-operations
level: Intermediate
k8s_version: 1.31
tags: [kubernetes, operations, troubleshooting, debugging]
status: draft
---

# Troubleshooting

## 1. Summary

Troubleshooting follows a path: find the failing object, read its events, then read its logs. The pod status and the event text name the layer that failed. Work from the outside in: cluster, node, workload, pod, container.

## 2. Why it matters

A failure has one cause, and the event text usually names it. Random changes hide the cause and can make a second fault. A fixed order of checks finds the cause faster and leaves a record for the next person.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **Event** | A short record of a state change. |
| **Exit code** | The number that a container process returns. |
| **`OOMKilled`** | The reason for a kill by the kernel. |
| **`CrashLoopBackOff`** | A restart loop with a growing delay. |
| **`ContainerCreating`** | A pod that waits for volumes or network. |
| **`NotReady`** | A node or pod that fails a check. |
| **`kubectl debug`** | A command that adds a temporary container. |

## 4. How it works

The API server records events for most state changes. The default lifetime is 60 minutes.

The kubelet writes container logs to the node and reports container status to the API server.

The pod status holds `phase`, `conditions`, and `containerStatuses`. The `reason` field gives a short cause, for example `ImagePullBackOff`.

A container exit code is a strong clue: 0 is success, 1 is a general error, 137 is a SIGKILL (often `OOMKilled`), and 143 is a SIGTERM.

> **NOTE:** `kubectl describe` merges the events of the object, so it shows the last state changes. Use `kubectl get events --field-selector involvedObject.name=<name>` for one object.

## 5. Diagrams

```mermaid
flowchart TD
  S[Failure] --> P{Pod phase}
  P -->|Pending| SCH[Check scheduler event]
  P -->|Waiting| IMG[Check image and config]
  P -->|Running| LOG[Check logs and probes]
  P -->|Failed| EXIT[Check exit code]
```

The diagram shows the branch for each pod phase.

```mermaid
sequenceDiagram
  participant U as Operator
  participant A as API server
  participant K as Kubelet
  U->>A: get pod
  A-->>U: status and events
  U->>K: logs and exec
  K-->>U: container output
  U->>A: apply fix
```

The sequence shows the order of the checks and the fix.

## 6. Example

A pod that shows its failure reason in the status:

```yaml
apiVersion: v1
kind: Pod
metadata:
  name: demo
spec:
  containers:
    - name: app
      image: ghcr.io/example/app:9.9.9    # Tag that does not exist
      resources:
        requests:
          cpu: 100m
          memory: 128Mi
```

The status shows:

```yaml
status:
  phase: Pending
  containerStatuses:
    - name: app
      state:
        waiting:
          reason: ImagePullBackOff       # The image cannot be pulled
          message: Back-off pulling image "ghcr.io/example/app:9.9.9"
```

## 7. Procedure

1. Do this: check the object state.
   ```bash
   kubectl get pod demo -o wide
   ```
   Expected output for a missing image:
   ```
   NAME   READY   STATUS             RESTARTS   AGE
   demo   0/1     ImagePullBackOff   0          30s
   ```
2. Do this: read the events.
   ```bash
   kubectl describe pod demo | tail -8
   ```
   Expected output: `Failed to pull image` with the reason.
3. Do this: read the log of the previous run.
   ```bash
   kubectl logs demo --previous
   ```
4. Do this: check the exit code.
   ```bash
   kubectl get pod demo -o jsonpath='{.status.containerStatuses[0].lastState.terminated.exitCode}'
   ```
5. Do this: check the node of the pod.
   ```bash
   kubectl describe node $(kubectl get pod demo -o jsonpath='{.spec.nodeName}') | grep -A6 Conditions
   ```
6. Do this: start a debug container on a running pod (changes the cluster).
   ```bash
   kubectl debug -it demo --image=busybox:1.36 --target=app
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| `Pending` with `Insufficient cpu` | No node has free request capacity | Lower the request or add a node. |
| `ImagePullBackOff` | Wrong tag or missing credentials | Fix the image or the pull `Secret`. |
| `CreateContainerConfigError` | Missing `ConfigMap` or `Secret` key | Create the object or the key. |
| `CrashLoopBackOff` | The app exits at start | Read the log and the exit code. |
| Pod is `Running` but not ready | Readiness probe fails | Check the probe path and the port. |
| `OOMKilled` | Memory limit is too low | Raise the limit. |
| Service returns `503` | No ready endpoints | Check the selector and the readiness. |

## 9. Best practices

1. Read events before you change a manifest.
2. Read the exit code before you restart a pod.
3. Change one thing at a time.
4. Write down the cause in the incident record.
5. Use `kubectl debug` instead of restarting for a live check.

## 10. Related topics

- [`kubectl` essentials](01-kubectl-essentials.md)
- [Observability](02-observability.md)
- [Probes and lifecycle](../02-workloads/07-probes-and-lifecycle.md)
- [Services](../04-networking/02-services.md)

## 11. Check yourself

1. Which command shows the events of one object?
2. What does exit code 137 usually mean?
3. Which phase has no node yet?
4. Which status shows a wrong image tag?
5. Which command adds a debug container to a pod?

<details>
<summary>Answers</summary>

1. `kubectl describe` or `kubectl get events --field-selector involvedObject.name=...`.
2. A SIGKILL, often `OOMKilled`.
3. `Pending`.
4. `ImagePullBackOff`.
5. `kubectl debug`.

</details>

## 12. Quick reference

```bash
kubectl get pod p -o wide                 # Status and node
kubectl describe pod p                    # Events
kubectl logs p --previous                 # Last run
kubectl get pod p -o jsonpath='{.status.containerStatuses[0].state}'
kubectl get events --field-selector involvedObject.name=p
kubectl debug -it p --image=busybox:1.36 --target=app
kubectl get endpointslices -l kubernetes.io/service-name=web
```
