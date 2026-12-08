---
title: kubectl essentials
section: 08-operations
level: Beginner
k8s_version: 1.31
tags: [kubernetes, operations, kubectl]
status: draft
---

# kubectl essentials

## 1. Summary

`kubectl` is the command-line client for the API server. It reads a kubeconfig file for the endpoint and the credentials. Most daily work uses `get`, `describe`, `logs`, `exec`, `apply`, and `delete`.

## 2. Why it matters

You must read cluster state quickly during an incident. A context error sends commands to the wrong cluster. A wrong namespace hides the object. These skills save time and prevent mistakes.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **Context** | A cluster, a user, and a namespace together. |
| **`kubeconfig`** | The file with contexts and credentials. |
| **Output format** | `-o yaml`, `-o json`, `-o wide`, `-o name`, or a custom column. |
| **Field selector** | A filter on object fields. |
| **Label selector** | A filter on labels. |
| **Dry run** | A request that does not save. |
| **Server-side apply** | An apply that the server tracks field by field. |

## 4. How it works

`kubectl` builds an HTTPS request from the context. It authenticates with the token or the certificate in the kubeconfig.

It reads the discovery data to map a resource name to a URL path. Then it sends the request and prints the response in the chosen format.

`kubectl apply` sends the manifest with the `kubectl.kubernetes.io/last-applied-configuration` annotation. The server compares the fields and patches the object.

`kubectl apply --server-side` moves the merge to the server. It handles large objects and several writers better.

> **NOTE:** `kubectl create` fails when the object exists. `kubectl apply` creates or updates, so prefer it in scripts.

## 5. Diagrams

```mermaid
flowchart TD
  CLI[kubectl] --> KC[kubeconfig]
  KC --> CTX[Context]
  CTX --> API[API server]
  API --> OUT[Output format]
  API --> ACT[Action]
```

The diagram shows the path from a command to a result.

```mermaid
sequenceDiagram
  participant U as kubectl
  participant A as API server
  U->>A: GET /api/v1/namespaces/default/pods
  A-->>U: JSON list
  U->>U: Format table
  U-->>U: Print result
```

The sequence shows one read request.

## 6. Example

A kubeconfig context:

```yaml
apiVersion: v1
kind: Config
current-context: dev          # Active context
clusters:
  - name: dev
    cluster:
      server: https://127.0.0.1:6443   # API endpoint
      certificate-authority-data: LS0tLS1CRUdJTi...  # Base64 CA
contexts:
  - name: dev
    context:
      cluster: dev
      user: dev-user
      namespace: team-a       # Default namespace for this context
users:
  - name: dev-user
    user:
      token: REDACTED         # Use a file path or an exec plugin
```

## 7. Procedure

1. Do this: show the active context.
   ```bash
   kubectl config current-context
   ```
   Expected output:
   ```
   kind-kind
   ```
2. Do this: list the contexts.
   ```bash
   kubectl config get-contexts
   ```
3. Do this: switch context.
   ```bash
   kubectl config use-context kind-kind
   ```
4. Do this: list pods with extras.
   ```bash
   kubectl get pods -A -o wide
   ```
5. Do this: read one object as YAML.
   ```bash
   kubectl get pod web -o yaml
   ```
6. Do this: apply a manifest with a dry run.
   ```bash
   kubectl apply -f deploy.yaml --dry-run=server
   ```
7. Do this: watch a resource.
   ```bash
   kubectl get pods -w
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| `connection refused` | Wrong endpoint or the cluster is down | Check the context and the API server. |
| Object not found | Wrong namespace | Add `-n` or use `-A`. |
| `unknown flag` | Wrong syntax or version | Run `kubectl <verb> --help`. |
| Output is truncated | Terminal width | Use `-o yaml` or `--no-headers`. |
| Apply overwrites a change | Another writer changed the field | Use server-side apply with one owner. |

## 9. Best practices

1. Set a default namespace in the context.
2. Use `apply`, not `create`, in scripts.
3. Use `--dry-run=server` before a risky change.
4. Use JSONPath for values in scripts.
5. Keep one kubeconfig per cluster.

## 10. Related topics

- [Troubleshooting](03-troubleshooting.md)
- [Observability](02-observability.md)
- [`kubectl` cheat sheet](../cheatsheets/kubectl.md)

## 11. Check yourself

1. Which file holds contexts and credentials?
2. Which flag shows a custom column?
3. Which command shows the active context?
4. What is the difference between `create` and `apply`?
5. Which flag tests a manifest without saving?

<details>
<summary>Answers</summary>

1. `kubeconfig`.
2. `-o custom-columns`.
3. `kubectl config current-context`.
4. `create` fails if the object exists; `apply` creates or updates.
5. `--dry-run=server`.

</details>

## 12. Quick reference

```bash
kubectl config get-contexts               # Contexts
kubectl config use-context NAME           # Switch
kubectl get all -n default                # Common objects
kubectl get pods -o wide                  # More columns
kubectl get pod p -o jsonpath='{.status.podIP}'
kubectl apply -f f.yaml                   # Create or update
kubectl delete -f f.yaml                  # Remove
kubectl describe pod p                    # Details and events
kubectl logs p -f                         # Follow logs
kubectl exec -it p -- sh                  # Shell
kubectl explain svc.spec --recursive       # Help
```
