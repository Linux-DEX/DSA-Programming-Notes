---
title: Authentication and RBAC
section: 07-security
level: Intermediate
k8s_version: 1.31
tags: [kubernetes, security, rbac, authentication]
status: draft
---

# Authentication and RBAC

## 1. Summary

Authentication identifies the caller. Authorization decides what the caller may do. Kubernetes uses RBAC for authorization by default. A `Role` and a `RoleBinding` work inside one namespace; a `ClusterRole` and a `ClusterRoleBinding` work for the whole cluster.

## 2. Why it matters

Every API request needs a decision. A broad binding lets a compromised pod change the cluster. A missing binding breaks a controller. Least privilege is the main control on the API server, so you must read and write RBAC rules with care.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **User** | A caller outside the cluster, for example a certificate name. |
| **Group** | A set of users or service accounts. |
| **`ServiceAccount`** | An identity for a pod. |
| **`Role`** | A set of rules in one namespace. |
| **`ClusterRole`** | A set of rules for the cluster. |
| **`RoleBinding`** | A link between a subject and a `Role`. |
| **Verb** | An action such as `get`, `list`, `create`, `delete`. |

## 4. How it works

The API server takes the identity from a client certificate, a bearer token, or an authenticating proxy. It maps the identity to a user and groups.

Then it checks the request against the authorization mode chain. With `Node,RBAC`, the node authorizer handles kubelet requests and RBAC handles the rest.

RBAC rules name an API group, a resource, and a verb. A rule can also name a resource name, which limits it to one object.

Bindings attach rules to subjects. A `RoleBinding` can reference a `ClusterRole`, but the permission stays inside the namespace.

Permissions are additive. There is no deny rule; remove a binding to remove a permission.

> **NOTE:** `system:masters` group members bypass RBAC. Do not add people to it.

> **WARNING:** A `ClusterRoleBinding` to `cluster-admin` gives full control of the cluster. Grant it only with a clear reason and a review.

## 5. Diagrams

```mermaid
flowchart TD
  REQ[API request] --> AUTHN[Authenticate]
  AUTHN --> AUTHZ[Authorize]
  AUTHZ --> RB[RoleBinding]
  RB --> R[Role rules]
  AUTHZ --> CRB[ClusterRoleBinding]
  CRB --> CR[ClusterRole rules]
```

The diagram shows that both binding types feed the authorization decision.

```mermaid
sequenceDiagram
  participant U as User
  participant A as API server
  participant R as RBAC
  U->>A: GET /pods
  A->>A: Identify user
  A->>R: Check rule
  R-->>A: Allowed or denied
  A-->>U: 200 or 403
```

The sequence shows the order of the two decisions.

## 6. Example

```yaml
apiVersion: rbac.authorization.k8s.io/v1
kind: Role
metadata:
  name: pod-reader
  namespace: team-a
rules:
  - apiGroups: [""]            # Core API group
    resources: ["pods"]
    verbs: ["get", "list", "watch"]   # Read only
---
apiVersion: rbac.authorization.k8s.io/v1
kind: RoleBinding
metadata:
  name: read-pods
  namespace: team-a
subjects:
  - kind: ServiceAccount
    name: viewer
    namespace: team-a          # Subject namespace
  - kind: Group
    name: dev-team
    apiGroup: rbac.authorization.k8s.io
roleRef:
  kind: Role                   # Role or ClusterRole
  name: pod-reader
  apiGroup: rbac.authorization.k8s.io
```

## 7. Procedure

1. Do this: check what the current user can do.
   ```bash
   kubectl auth can-i create deployments
   ```
   Expected output:
   ```
   yes
   ```
2. Do this: check as another identity.
   ```bash
   kubectl auth can-i list secrets --as=system:serviceaccount:team-a:viewer
   ```
   Expected output:
   ```
   no
   ```
3. Do this: list the permissions of a subject.
   ```bash
   kubectl auth can-i --list --as=system:serviceaccount:team-a:viewer -n team-a
   ```
4. Do this: create the role and the binding (changes the cluster).
   ```bash
   kubectl apply -f rbac.yaml
   ```
   Expected output:
   ```
   role.rbac.authorization.k8s.io/pod-reader created
   rolebinding.rbac.authorization.k8s.io/read-pods created
   ```
5. Do this: repeat the check.
   ```bash
   kubectl auth can-i list pods --as=system:serviceaccount:team-a:viewer -n team-a
   ```
   Expected output:
   ```
   yes
   ```
6. Do this: find broad bindings.
   ```bash
   kubectl get clusterrolebinding -o json | grep -B2 cluster-admin
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| `403 Forbidden` after a deploy | The `ServiceAccount` has no binding | Add a `RoleBinding`. |
| Works in one namespace only | The binding is a `RoleBinding` | Use a `ClusterRoleBinding` if needed. |
| Cannot read a resource type | The rule names a different resource | Check the plural resource name. |
| `cannot list resource` for custom objects | Wrong `apiGroups` value | Use the full group name. |
| Everyone can do everything | A default broad binding | Remove it and test again. |

## 9. Best practices

1. Grant the smallest verb set that works.
2. Bind to `ServiceAccounts`, not to users, for applications.
3. Use one namespace per team.
4. Audit `cluster-admin` bindings on a schedule.
5. Test permissions with `kubectl auth can-i --as`.

## 10. Related topics

- [ServiceAccounts](02-serviceaccounts.md)
- [Pod security and context](03-pod-security-context.md)
- [API server](../01-architecture/02-api-server.md)
- [Namespaces, labels, annotations](../03-configuration/04-namespaces-labels-annotations.md)

## 11. Check yourself

1. Which object type works only in one namespace?
2. Are RBAC rules additive or subtractive?
3. Which group bypasses RBAC?
4. Which verb set allows read-only access?
5. Which command tests a permission as another user?

<details>
<summary>Answers</summary>

1. `Role` and `RoleBinding`.
2. Additive.
3. `system:masters`.
4. `get`, `list`, `watch`.
5. `kubectl auth can-i --as`.

</details>

## 12. Quick reference

```bash
kubectl auth can-i create pods            # Current identity
kubectl auth can-i --list                 # All permissions
kubectl auth can-i get secrets --as=system:serviceaccount:ns:sa
kubectl create role r --verb=get --resource=pods -n team-a
kubectl create rolebinding b --role=r --serviceaccount=team-a:viewer -n team-a
kubectl get role,rolebinding -n team-a
```

| Subject kind | Scope |
|--------------|-------|
| `User` | Named person or certificate |
| `Group` | Set of users |
| `ServiceAccount` | Pod identity |
