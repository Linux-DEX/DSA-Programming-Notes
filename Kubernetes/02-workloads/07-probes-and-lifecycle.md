---
title: Probes and pod lifecycle
section: 02-workloads
level: Intermediate
k8s_version: 1.31
tags: [kubernetes, workloads, probes, lifecycle]
status: draft
---

# Probes and pod lifecycle

## 1. Summary

A probe is a check that the kubelet runs against a container. Kubernetes has startup, readiness, and liveness probes. A container also has lifecycle hooks that run at start and before stop. Probes control traffic and restarts; hooks control setup and shutdown.

## 2. Why it matters

A readiness probe decides if a pod receives traffic. A liveness probe decides if the kubelet restarts a pod. A wrong probe restarts healthy pods or sends traffic to pods that cannot serve. Most "random 502" incidents come from a missing readiness probe.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **Startup probe** | A check that runs first; it disables other probes until it passes. |
| **Readiness probe** | A check that decides if the pod receives traffic. |
| **Liveness probe** | A check that decides if the kubelet restarts the container. |
| **`initialDelaySeconds`** | The wait before the first check. |
| **`periodSeconds`** | The time between checks. |
| **`failureThreshold`** | The number of failed checks before the action. |
| **Lifecycle hook** | `postStart` or `preStop` command for a container. |
| **Termination grace period** | The time between `SIGTERM` and `SIGKILL`. |

## 4. How it works

The kubelet sends each probe as a command, an HTTP GET, a TCP connect, or a gRPC health call.

A startup probe protects a slow start. While it runs, the liveness and readiness probes do not run. If it fails `failureThreshold` times, the kubelet restarts the container.

A readiness probe controls the `Ready` condition of the pod. A `Service` sends traffic only to ready pods. A failing readiness probe removes the pod from the endpoints but does not restart it.

A liveness probe restarts the container after too many failures. Use it only to detect a process that cannot recover on its own.

When a pod is deleted, the kubelet runs the `preStop` hook, then sends `SIGTERM`. After `terminationGracePeriodSeconds`, it sends `SIGKILL`.

> **WARNING:** Do not point a liveness probe at a dependency such as a database. A dependency outage then restarts every pod and makes the outage worse.

## 5. Diagrams

```mermaid
flowchart TD
  S[Startup probe] -->|Pass| R[Readiness probe]
  S -->|Fail| RS[Restart container]
  R -->|Pass| T[Send traffic]
  R -->|Fail| NT[Remove from endpoints]
  L[Liveness probe] -->|Fail| RS
```

The diagram shows which probe controls traffic and which one controls restarts.

```mermaid
stateDiagram-v2
  [*] --> Pending
  Pending --> Running: Node starts pod
  Running --> NotReady: Readiness fails
  NotReady --> Running: Readiness passes
  Running --> Terminating: Delete
  Terminating --> [*]: Grace period ends
```

The state diagram shows the pod phases and the readiness changes.

## 6. Example

```yaml
apiVersion: v1
kind: Pod
metadata:
  name: api
spec:
  terminationGracePeriodSeconds: 30   # Time for a clean stop
  containers:
    - name: api
      image: ghcr.io/example/api:1.0
      ports:
        - containerPort: 8080
      startupProbe:                   # Covers a slow boot
        httpGet:
          path: /healthz
          port: 8080
        failureThreshold: 30          # 30 tries times 2 s
        periodSeconds: 2
      readinessProbe:                 # Controls Service traffic
        httpGet:
          path: /ready
          port: 8080
        periodSeconds: 5
        failureThreshold: 3
      livenessProbe:                  # Restarts a stuck process
        httpGet:
          path: /healthz
          port: 8080
        periodSeconds: 10
        failureThreshold: 3
      lifecycle:
        preStop:
          exec:
            command: ["sh", "-c", "sleep 5"]   # Let the proxy drain
```

## 7. Procedure

1. Do this: create the pod (changes the cluster).
   ```bash
   kubectl apply -f pod.yaml
   ```
2. Do this: check the `Ready` state.
   ```bash
   kubectl get pod api
   ```
   Expected output:
   ```
   NAME   READY   STATUS    RESTARTS   AGE
   api    1/1     Running   0          20s
   ```
3. Do this: watch the probe events.
   ```bash
   kubectl describe pod api | grep -A5 Events
   ```
   Expected output includes `Readiness probe passed` or `Liveness probe failed`.
4. Do this: see the condition changes.
   ```bash
   kubectl get pod api -o jsonpath='{range .status.conditions[*]}{.type}={.status}{"\n"}{end}'
   ```
5. Do this: break the readiness path and watch the effect.
   ```bash
   kubectl exec api -- rm /app/ready
   kubectl get pod api -w
   ```
   Expected output: `READY` changes to `0/1`; the pod is not restarted.

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| Pod restarts every few minutes | Liveness probe is too strict | Raise `failureThreshold` or `timeoutSeconds`. |
| `READY 0/1` but `Running` | Readiness probe path is wrong | Check the path, the port, and the log. |
| No traffic to new pods | No readiness probe, or a failing one | Fix the probe or the application. |
| Requests fail during rollout | `preStop` is too short | Add a `preStop` sleep and raise the grace period. |
| Slow start is killed | No startup probe | Add a startup probe with a high threshold. |

## 9. Best practices

1. Add a readiness probe to every service container.
2. Use a startup probe for applications with a slow boot.
3. Keep liveness checks independent of external services.
4. Set `terminationGracePeriodSeconds` above the longest request.
5. Use a `preStop` hook to let load balancers drain connections.

## 10. Related topics

- [Pods](01-pods.md)
- [Deployments](03-deployments.md)
- [Troubleshooting](../08-operations/03-troubleshooting.md)

## 11. Check yourself

1. Which probe removes a pod from `Service` endpoints?
2. Which probe restarts a container?
3. Which probe runs before the other probes?
4. What command does the kubelet send at pod deletion?
5. Why should a liveness probe avoid a database check?

<details>
<summary>Answers</summary>

1. The readiness probe.
2. The liveness probe.
3. The startup probe.
4. `SIGTERM`, after the `preStop` hook.
5. A database outage would restart all replicas at once.

</details>

## 12. Quick reference

```bash
kubectl get pods -o wide                  # READY column
kubectl describe pod p | grep -i probe    # Probe config and events
kubectl get pod p -o jsonpath='{.status.conditions}'
kubectl logs p --previous                 # Log before the restart
kubectl delete pod p --grace-period=0 --force  # Last resort
```

| Probe | Action on failure |
|-------|-------------------|
| `startupProbe` | Restart the container |
| `readinessProbe` | Remove the pod from endpoints |
| `livenessProbe` | Restart the container |
| `grpc` probe | Health check over gRPC, stable in 1.27 and later |
