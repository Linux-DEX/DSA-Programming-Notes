---
title: CRDs and operators
section: 09-ecosystem
level: Intermediate
k8s_version: 1.31
tags: [kubernetes, ecosystem, crd, operators]
status: draft
---

# CRDs and operators

## 1. Summary

A `CustomResourceDefinition` adds a new object type to the API server. A custom resource is an instance of that type. An operator is a controller that watches custom resources and manages the real system.

## 2. Why it matters

Kubernetes gives you `Deployment` and `Service`, not "database" or "queue". An operator packages the knowledge of a complex system as code. It replaces a runbook with a control loop, so a restore or a scaling step becomes one object.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **CRD** | `CustomResourceDefinition`: the schema of a new type. |
| **Custom resource** | One object of a type that a CRD defines. |
| **Operator** | A controller with domain knowledge. |
| **`subresources.status`** | A separate status write path. |
| **Conversion webhook** | A hook that converts between versions. |
| **`printerColumns`** | Extra columns for `kubectl get`. |
| **Aggregation** | An API server that extends the main API. |

## 4. How it works

You apply a CRD. The API server serves a new endpoint for the group and version in the CRD.

The CRD holds an OpenAPI schema. The server validates each custom resource against the schema before it saves the object.

An operator runs as a `Deployment` with a `ServiceAccount`. It watches the custom resources and creates the objects it needs, for example pods and claims.

The `status` subresource lets the operator write the observed state without a conflict with the spec.

Version changes need a conversion strategy: `None`, `Webhook`, or `Storage` version priority.

> **NOTE:** A CRD is not a program. It adds a type; only an operator makes that type do work.

## 5. Diagrams

```mermaid
flowchart TD
  CRD[CRD] --> API[New API endpoint]
  API --> CR[Custom resource]
  CR --> OP[Operator]
  OP --> RS[ReplicaSet]
  OP --> PVC[Claims]
  RS --> POD[Pods]
```

The diagram shows that the operator turns one custom object into normal objects.

```mermaid
sequenceDiagram
  participant U as User
  participant A as API server
  participant O as Operator
  U->>A: Create Database object
  A->>O: Watch event
  O->>A: Create StatefulSet
  O->>A: Set status Ready
  A-->>U: Object is ready
```

The sequence shows one reconciliation of a custom resource.

## 6. Example

```yaml
apiVersion: apiextensions.k8s.io/v1
kind: CustomResourceDefinition
metadata:
  name: databases.example.com       # Plural and group
spec:
  group: example.com
  scope: Namespaced                 # Or Cluster
  names:
    plural: databases
    singular: database
    kind: Database
    shortNames: ["db"]              # kubectl get db
  versions:
    - name: v1
      served: true                  # Clients may use this version
      storage: true                 # Stored in etcd in this version
      schema:
        openAPIV3Schema:
          type: object
          properties:
            spec:
              type: object
              properties:
                size:
                  type: string
                  enum: ["small", "large"]
              required: ["size"]
      subresources:
        status: {}                  # Separate status writes
      additionalPrinterColumns:
        - name: Size
          type: string
          jsonPath: .spec.size
```

## 7. Procedure

1. Do this: list the installed CRDs.
   ```bash
   kubectl get crd
   ```
   Expected output: the CRD names, for example `databases.example.com`.
2. Do this: install the CRD (changes the cluster).
   ```bash
   kubectl apply -f crd.yaml
   ```
   Expected output:
   ```
   customresourcedefinition.apiextensions.k8s.io/databases.example.com created
   ```
3. Do this: check the new resource type.
   ```bash
   kubectl api-resources | grep example.com
   ```
   Expected output: `databases` in the `example.com` group.
4. Do this: create a custom object (changes the cluster).
   ```bash
   kubectl apply -f database.yaml
   ```
5. Do this: check the printer column.
   ```bash
   kubectl get db
   ```
   Expected output:
   ```
   NAME     SIZE    AGE
   orders   small   5s
   ```
6. Do this: inspect the schema.
   ```bash
   kubectl explain database.spec
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| `no matches for kind` | The CRD is not installed | Apply the CRD first. |
| Create is rejected | The value fails the schema | Fix the field or the enum. |
| Status never changes | The operator is not running | Check the operator `Deployment` log. |
| Upgrade breaks clients | Wrong conversion strategy | Add a conversion webhook. |
| CRD delete removes data | All custom resources go with it | Back up the objects first. |

## 9. Best practices

1. Always set a schema, so the server validates the object.
2. Enable the status subresource.
3. Keep one storage version and serve older ones with conversion.
4. Version your CRD with the operator.
5. Back up custom resources like any other data.

## 10. Related topics

- [Controller manager](../01-architecture/05-controller-manager.md)
- [Helm and Kustomize](02-helm-kustomize.md)
- [GitOps](03-gitops.md)
- [API server](../01-architecture/02-api-server.md)

## 11. Check yourself

1. What does a CRD add?
2. Which field marks the version that `etcd` stores?
3. Which subresource gives a separate status write?
4. What makes a custom resource act on the cluster?
5. Which field adds a `kubectl get` column?

<details>
<summary>Answers</summary>

1. A new API type.
2. `storage: true`.
3. The `status` subresource.
4. An operator or controller.
5. `additionalPrinterColumns`.

</details>

## 12. Quick reference

```bash
kubectl get crd                            # All definitions
kubectl api-resources                      # All types
kubectl get db                             # Custom objects
kubectl explain database.spec              # Schema
kubectl get crd databases.example.com -o yaml
kubectl delete crd databases.example.com   # Removes all objects too
```
