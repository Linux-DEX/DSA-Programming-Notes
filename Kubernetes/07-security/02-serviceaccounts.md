---
title: ServiceAccounts
section: 07-security
level: Intermediate
k8s_version: 1.31
tags: [kubernetes, security, serviceaccount, tokens]
status: draft
---

# ServiceAccounts

## 1. Summary

A `ServiceAccount` is an identity for a process that runs in a pod. The API server issues a short-lived token for it. RBAC rules give that identity permissions.

## 2. Why it matters

An application may need to read a `ConfigMap` or list pods. It must not use a person's credentials. A `ServiceAccount` gives a narrow identity that you can rotate and audit. A default account with broad rights is a common weakness.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **`ServiceAccount`** | A namespaced identity for pods. |
| **Token** | A signed credential with an expiry. |
| **Audience** | The intended recipient of a token. |
| **Bound token** | A token tied to one pod and its lifetime. |
| **Automount** | The rule that puts a token in the pod. |
| **TokenRequest** | The API call that creates a token. |

## 4. How it works

Every namespace has a `default` `ServiceAccount`. A pod that names no account uses it.

With automount enabled, the kubelet projects a bound token into the pod at `/var/run/secrets/kubernetes.io/serviceaccount/token`. The token is valid for a limited time, and the kubelet rotates it.

The pod also gets a CA certificate and a namespace file in the same directory. Client libraries read all three.

A token has an audience and a set of claims. The API server checks the token signature, the expiry, and the audience.

You can create a token on demand with `kubectl create token`. That token is not bound to a pod, so it lives until it expires.

> **NOTE:** Since version 1.24, no long-lived token `Secret` is created for a `ServiceAccount` by default. Use bound tokens, or create a token `Secret` only when a tool needs a static value.

## 5. Diagrams

```mermaid
flowchart TD
  SA[ServiceAccount] --> TR[TokenRequest]
  TR --> TOK[Bound token]
  TOK --> POD[Pod volume]
  POD --> APP[Application]
  APP --> API[API server]
```

The diagram shows how a pod gets and uses a token.

```mermaid
sequenceDiagram
  participant K as Kubelet
  participant A as API server
  participant P as Pod
  K->>A: TokenRequest
  A-->>K: JWT with expiry
  K->>P: Mount token file
  P->>A: Request with token
  A-->>P: Authorized response
```

The sequence shows the token request at pod start.

## 6. Example

```yaml
apiVersion: v1
kind: ServiceAccount
metadata:
  name: config-reader
  namespace: team-a
automountServiceAccountToken: true   # Put a token in pods that use this account
---
apiVersion: apps/v1
kind: Deployment
metadata:
  name: api
  namespace: team-a
spec:
  replicas: 2
  selector:
    matchLabels:
      app: api
  template:
    metadata:
      labels:
        app: api
    spec:
      serviceAccountName: config-reader   # Pod identity
      automountServiceAccountToken: false  # Turn off for pods that do not need it
      containers:
        - name: api
          image: ghcr.io/example/api:1.0
```

The pod spec above sets both fields to show the choice. Use `true` only when the application calls the API.

## 7. Procedure

1. Do this: create the account (changes the cluster).
   ```bash
   kubectl create serviceaccount config-reader -n team-a
   ```
   Expected output:
   ```
   serviceaccount/config-reader created
   ```
2. Do this: create a short-lived token (changes nothing).
   ```bash
   kubectl create token config-reader -n team-a --duration=1h
   ```
   Expected output: a JWT string.
3. Do this: grant read access (changes the cluster).
   ```bash
   kubectl create rolebinding config-read \
     --clusterrole=view \
     --serviceaccount=team-a:config-reader \
     -n team-a
   ```
4. Do this: check the identity from inside a pod.
   ```bash
   kubectl exec api -n team-a -- cat /var/run/secrets/kubernetes.io/serviceaccount/namespace
   ```
   Expected output:
   ```
   team-a
   ```
5. Do this: test the permission.
   ```bash
   kubectl auth can-i get configmaps --as=system:serviceaccount:team-a:config-reader -n team-a
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| `401 Unauthorized` from the API | Token is missing or expired | Check the mount and the expiry. |
| `403 Forbidden` | No binding for the account | Add a `RoleBinding`. |
| Pod uses cluster permissions | It runs as the `default` account with a broad binding | Create a dedicated account. |
| Token file is missing | Automount is off | Set `automountServiceAccountToken: true`. |
| Old token still works | A static token `Secret` was created | Delete the `Secret` and use bound tokens. |

## 9. Best practices

1. Create one account for each application.
2. Turn off automount when the app does not call the API.
3. Bind the smallest role that works.
4. Use short token durations.
5. Do not create long-lived token `Secret` objects.

## 10. Related topics

- [Authentication and RBAC](01-authn-authz-rbac.md)
- [Pod security and context](03-pod-security-context.md)
- [Admission and supply chain](04-admission-secrets-supply-chain.md)

## 11. Check yourself

1. Which account does a pod use by default?
2. Where does the kubelet mount the token?
3. What limits the life of a bound token?
4. Which command creates a token for a test?
5. Why turn off automount?

<details>
<summary>Answers</summary>

1. The `default` account in its namespace.
2. `/var/run/secrets/kubernetes.io/serviceaccount/`.
3. Its expiry and the pod lifetime.
4. `kubectl create token`.
5. A stolen token is useless if the pod never receives one.

</details>

## 12. Quick reference

```bash
kubectl create serviceaccount sa -n ns    # Create (changes the cluster)
kubectl get sa -n ns                      # List
kubectl create token sa -n ns --duration=1h
kubectl auth can-i --list --as=system:serviceaccount:ns:sa
kubectl get pod p -o jsonpath='{.spec.serviceAccountName}'
```

| Field | Meaning |
|-------|---------|
| `spec.serviceAccountName` | Pod identity |
| `automountServiceAccountToken` | Mount a token or not |
| `audiences` | Allowed token audiences |
