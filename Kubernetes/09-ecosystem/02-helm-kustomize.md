---
title: Helm and Kustomize
section: 09-ecosystem
level: Intermediate
k8s_version: 1.31
tags: [kubernetes, ecosystem, helm, kustomize]
status: draft
---

# Helm and Kustomize

## 1. Summary

Helm is a package manager that templates manifests and tracks releases. Kustomize patches plain YAML without templates. Both create manifests for `kubectl apply`. Kustomize is built into `kubectl`.

## 2. Why it matters

You repeat the same manifests for each environment. Copy and paste drifts over time. A package tool keeps one source and a small set of differences. It also records what is installed, so an upgrade and a rollback are possible.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **Chart** | A Helm package: templates, values, and metadata. |
| **Values** | The inputs that fill a chart template. |
| **Release** | One installed instance of a chart. |
| **Revision** | One version of a release. |
| **Kustomization** | The file that lists resources and patches. |
| **Base and overlay** | The shared source and an environment change. |
| **Patch** | A change that Kustomize applies to a resource. |

## 4. How it works

Helm renders the templates with the values, then sends the objects to the API server. It stores a release record in a `Secret` in the namespace.

`helm upgrade` renders and applies a new revision. `helm rollback` returns to an earlier revision.

Kustomize reads a `kustomization.yaml`, loads the resources, applies the patches, and prints the result. `kubectl apply -k` runs it and sends the output.

Kustomize has no release record. The manifest is the record; `kubectl` compares it with the live object.

> **NOTE:** Kustomize ships inside `kubectl` 1.31 as `kubectl kustomize`. A separate binary gives newer features.

## 5. Diagrams

```mermaid
flowchart TD
  CH[Chart templates] --> R[Render with values]
  R --> API[API server]
  V[Values files] --> R
  K[Kustomization] --> B[Base manifests]
  B --> P[Apply patches]
  P --> API
```

The diagram shows the two paths to the same API.

```mermaid
sequenceDiagram
  participant U as User
  participant H as Helm
  participant A as API server
  U->>H: helm upgrade
  H->>H: Render templates
  H->>A: Apply objects
  H->>A: Store revision
  A-->>U: Release updated
```

The sequence shows that Helm keeps a revision record.

## 6. Example

A chart value file for one environment:

```yaml
# values-prod.yaml
replicaCount: 5                # Overrides the chart default
image:
  repository: ghcr.io/example/api
  tag: "1.4.2"                 # Fixed tag
resources:
  requests:
    cpu: 500m
    memory: 512Mi
ingress:
  enabled: true
  host: api.example.com
```

A Kustomize overlay for the same change:

```yaml
# overlays/prod/kustomization.yaml
apiVersion: kustomize.config.k8s.io/v1beta1
kind: Kustomization
resources:
  - ../../base                 # Shared manifests
namespace: prod                # Set the namespace on all objects
images:
  - name: ghcr.io/example/api
    newTag: "1.4.2"            # Override the tag
replicas:
  - name: api
    count: 5                   # Override the replica count
patches:
  - path: resources.yaml       # Strategic merge patch
```

## 7. Procedure

1. Do this: add a chart repository.
   ```bash
   helm repo add bitnami https://charts.bitnami.com/bitnami
   helm repo update
   ```
2. Do this: render a chart without installing it.
   ```bash
   helm template myapp bitnami/nginx --set replicaCount=2
   ```
   Expected output: the rendered YAML.
3. Do this: install a release (changes the cluster).
   ```bash
   helm install myapp bitnami/nginx -f values-prod.yaml --namespace prod --create-namespace
   ```
   Expected output:
   ```
   STATUS: deployed
   ```
4. Do this: list the releases.
   ```bash
   helm list -A
   ```
5. Do this: upgrade and roll back (changes the cluster).
   ```bash
   helm upgrade myapp bitnami/nginx --set replicaCount=4 -n prod
   helm rollback myapp 1 -n prod
   ```
6. Do this: build and apply a kustomization (the apply changes the cluster).
   ```bash
   kubectl kustomize overlays/prod
   kubectl apply -k overlays/prod
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| `release already exists` | A release has that name | Use `helm upgrade --install` or a new name. |
| Values are ignored | Wrong file path or key | Run `helm template` and check the output. |
| Kustomize patch has no effect | Wrong `apiVersion`, `kind`, or `name` | Match the target object exactly. |
| `namespace` is ignored | The resource sets its own namespace | Remove it from the resource. |
| Upgrade changes resources you did not edit | Template version changed | Read the diff before the upgrade. |

## 9. Best practices

1. Keep one base and small overlays for each environment.
2. Pin chart versions.
3. Render and review the output before you apply.
4. Use Kustomize for small changes and Helm for complex packaging.
5. Store the values and overlays in Git.

## 10. Related topics

- [GitOps](03-gitops.md)
- [CRDs and operators](01-crd-operators.md)
- [Namespaces, labels, annotations](../03-configuration/04-namespaces-labels-annotations.md)

## 11. Check yourself

1. Which tool keeps a release record?
2. Which command renders a chart without installing it?
3. Which command applies a kustomization?
4. Where does Helm store a release record?
5. Which tool is built into `kubectl`?

<details>
<summary>Answers</summary>

1. Helm.
2. `helm template`.
3. `kubectl apply -k`.
4. In a `Secret` in the release namespace.
5. Kustomize.

</details>

## 12. Quick reference

```bash
helm repo add NAME URL                  # Add a repository
helm template REL CHART -f values.yaml  # Render only
helm install REL CHART -n NS --create-namespace
helm upgrade REL CHART -n NS
helm rollback REL REV -n NS
helm uninstall REL -n NS                # Remove (changes the cluster)
kubectl kustomize DIR                   # Render only
kubectl apply -k DIR                    # Apply (changes the cluster)
kubectl diff -k DIR                     # Show the difference
```

| File | Tool |
|------|------|
| `Chart.yaml` | Helm |
| `values.yaml` | Helm |
| `kustomization.yaml` | Kustomize |
