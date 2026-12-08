---
title: GitOps
section: 09-ecosystem
level: Intermediate
k8s_version: 1.31
tags: [kubernetes, ecosystem, gitops, argocd, flux]
status: draft
---

# GitOps

## 1. Summary

GitOps stores the desired cluster state in Git and lets a controller apply it. The controller compares the repository with the cluster and corrects the difference. A merge becomes a deployment.

## 2. Why it matters

A manual `kubectl apply` leaves no record of who changed what. Git gives a review, an audit trail, and a rollback. A drift correction loop stops a manual edit from lasting in production.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **Repository** | The Git source of truth for the manifests. |
| **Reconciler** | The controller that applies Git state to the cluster. |
| **Drift** | A live object that differs from Git. |
| **Sync** | One apply pass from Git to the cluster. |
| **Prune** | The removal of objects that left Git. |
| **Environment overlay** | A directory that adds the changes of one environment. |
| **Promotion** | The path of a change from dev to prod. |

## 4. How it works

The reconciler watches the repository and the cluster. On a change or on a timer, it renders the manifests and compares them with live objects.

It applies the difference and reports a sync status. With pruning enabled, it also deletes objects that are no longer in the repository.

Argo CD stores its state in CRD objects and has a web UI. Flux uses CRDs and Git repository objects.

Secrets must not live in plain Git. Use a sealed secret or an external secret store with a reference in Git.

> **WARNING:** A destructive sync with prune can delete objects that were never in Git, if they match an application's scope. Set the scope and the prune policy with care.

> **NOTE:** The exact CRDs depend on the tool and the version. Check the installed CRDs with `kubectl get crd | grep -i argoproj` or `flux`.

## 5. Diagrams

```mermaid
flowchart TD
  G[Git repository] --> R[Reconciler]
  R --> A[Apply to cluster]
  A --> L[Live objects]
  L --> C{Drift?}
  C -->|Yes| R
  C -->|No| OK[In sync]
```

The diagram shows the loop from Git to the cluster and back.

```mermaid
sequenceDiagram
  participant D as Developer
  participant G as Git
  participant R as Reconciler
  participant K as Cluster
  D->>G: Merge pull request
  G->>R: Webhook or poll
  R->>R: Render manifests
  R->>K: Apply changes
  R-->>D: Sync complete
```

The sequence shows one deployment through Git.

## 6. Example

An Argo CD `Application`:

```yaml
apiVersion: argoproj.io/v1alpha1
kind: Application
metadata:
  name: web
  namespace: argocd
spec:
  project: default
  source:
    repoURL: https://github.com/example/gitops.git
    targetRevision: main              # Branch or tag
    path: overlays/prod               # Kustomize or Helm path
  destination:
    server: https://kubernetes.default.svc
    namespace: prod
  syncPolicy:
    automated:
      prune: true                     # Delete objects removed from Git
      selfHeal: true                  # Revert manual drift
    syncOptions:
      - CreateNamespace=true
```

## 7. Procedure

1. Do this: check the reconciler pods.
   ```bash
   kubectl get pods -n argocd
   ```
   Expected output: the controller pods in `Running`.
2. Do this: apply the `Application` (changes the cluster).
   ```bash
   kubectl apply -f application.yaml
   ```
3. Do this: check the sync status.
   ```bash
   kubectl get application -n argocd web -o jsonpath='{.status.sync.status}'
   ```
   Expected output:
   ```
   Synced
   ```
4. Do this: check the health status.
   ```bash
   kubectl get application -n argocd web -o jsonpath='{.status.health.status}'
   ```
   Expected output:
   ```
   Healthy
   ```
5. Do this: create drift by hand (changes the cluster).
   ```bash
   kubectl scale deploy web -n prod --replicas=1
   ```
6. Do this: watch the controller correct the drift.
   ```bash
   kubectl get deploy web -n prod -w
   ```
   Expected output: the count returns to the Git value.

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| `OutOfSync` for a long time | A webhook is missing or the repository is unreachable | Check the controller log. |
| A sync fails on one object | A validation or admission error | Read the sync result and the object events. |
| Drift returns at once | A controller writes the same field | Remove the field from the other controller. |
| Pruned object is still there | Prune is off, or the finalizer holds it | Enable prune or remove the finalizer. |
| Secret values are in Git | Plain manifests were committed | Move to sealed or external secrets. |

## 9. Best practices

1. Keep one repository for the cluster state.
2. Use overlays for each environment, not branches.
3. Enable `selfHeal` and `prune` after the first stable sync.
4. Never keep plain secrets in Git.
5. Review the diff before you merge.

## 10. Related topics

- [Helm and Kustomize](02-helm-kustomize.md)
- [Secrets](../03-configuration/02-secrets.md)
- [Admission and supply chain](../07-security/04-admission-secrets-supply-chain.md)

## 11. Check yourself

1. What is the source of truth in GitOps?
2. What does `selfHeal` do?
3. What does `prune` delete?
4. Why must a merge be reviewed?
5. Why are plain secrets unsafe in Git?

<details>
<summary>Answers</summary>

1. The Git repository.
2. It reverts manual changes to the Git state.
3. Objects that are no longer in the repository.
4. The merge is the deployment decision.
5. Anyone with repository access can read them.

</details>

## 12. Quick reference

```bash
kubectl get application -n argocd         # Argo CD apps
kubectl get kustomization -n flux-system  # Flux objects
kubectl get application -o jsonpath='{.status.sync.status}'
kubectl get deploy -n prod                # Live state
kubectl diff -k overlays/prod             # Compare before merge
```

| Field | Meaning |
|-------|---------|
| `source.path` | Manifest path |
| `targetRevision` | Branch or tag |
| `syncPolicy.automated` | Auto sync |
| `prune` | Delete removed objects |
