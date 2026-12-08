---
title: Admission, secrets, supply chain
section: 07-security
level: Advanced
k8s_version: 1.31
tags: [kubernetes, security, admission, supplychain]
status: draft
---

# Admission, secrets, supply chain

## 1. Summary

Admission plugins check or change an object after authentication and before storage. Use them to enforce policy on images, namespaces, and security settings. Supply chain security covers the image from build to pull.

## 2. Why it matters

RBAC controls who may create an object; admission controls what the object may contain. A policy webhook stops a root pod or an unsigned image before it runs. Image signing and provenance prove where the code came from.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **Mutating webhook** | A plugin that can change an object. |
| **Validating webhook** | A plugin that can accept or reject an object. |
| **Policy engine** | A tool that runs policies as webhooks, for example Gatekeeper or Kyverno. |
| **Image digest** | A hash that identifies one image exactly. |
| **Signature** | A cryptographic proof of the image publisher. |
| **Provenance** | A record of how and where the image was built. |
| **SBOM** | A list of the components in an image. |

## 4. How it works

The API server sends an `AdmissionReview` object to a webhook over HTTPS. The webhook replies with `allowed: true` or `allowed: false` and an optional patch.

Failure policy matters. `Fail` blocks the request when the webhook is down. `Ignore` lets the request pass.

A policy engine stores policies as custom resources. The engine translates them into webhook decisions for each request.

For the image path, the build pipeline signs the image or records its digest. The cluster checks the signature at admission, then pulls the image by digest.

> **WARNING:** A webhook with `failurePolicy: Fail` is on the critical path. If it is unavailable, all matching creates fail. Run at least two replicas.

> **NOTE:** Sigstore `cosign`, Kyverno, and Gatekeeper are common tools. The exact fields depend on the tool version, so check its documentation.

## 5. Diagrams

```mermaid
flowchart TD
  REQ[API request] --> AUTHZ[Authz]
  AUTHZ --> MUT[Mutating webhook]
  MUT --> POL[Policy webhook]
  POL -->|Allowed| ETCD[(etcd)]
  POL -->|Denied| REJ[Rejection]
```

The diagram shows the webhook step between authorization and storage.

```mermaid
sequenceDiagram
  participant U as CI pipeline
  participant R as Registry
  participant A as API server
  participant W as Policy webhook
  U->>R: Sign and push image
  U->>A: Apply manifest by digest
  A->>W: AdmissionReview
  W->>R: Verify signature
  W-->>A: Allowed
```

The sequence shows the signature check during admission.

## 6. Example

A validating webhook configuration for a policy engine:

```yaml
apiVersion: admissionregistration.k8s.io/v1
kind: ValidatingWebhookConfiguration
metadata:
  name: policy-check
webhooks:
  - name: check.example.com
    admissionReviewVersions: ["v1"]
    sideEffects: None                  # No side effect on dry run
    failurePolicy: Fail                # Block when the webhook is down
    clientConfig:
      service:
        name: policy-webhook
        namespace: policy
        path: /validate
      caBundle: Cg==                   # Replace with the real CA bundle
    rules:
      - apiGroups: [""]
        apiVersions: ["v1"]
        operations: ["CREATE", "UPDATE"]
        resources: ["pods"]
```

## 7. Procedure

1. Do this: list the admission plugins that are enabled.
   ```bash
   kubectl get pods -n kube-system kube-apiserver-cp -o yaml | grep admission
   ```
2. Do this: list the webhook configurations.
   ```bash
   kubectl get validatingwebhookconfiguration,mutatingwebhookconfiguration
   ```
   Expected output: one line for each installed webhook.
3. Do this: create a pod that a policy rejects (changes the cluster).
   ```bash
   kubectl run bad --image=nginx:latest
   ```
   Expected output: a rejection message with the policy name.
4. Do this: check the policy reports.
   ```bash
   kubectl get clusterpolicyreport -A
   ```
   Expected output: a pass or fail count for each namespace.
5. Do this: resolve the image digest for a manifest.
   ```bash
   crane digest ghcr.io/example/api:1.0
   ```
   Expected output: `sha256:` followed by the digest.
6. Do this: verify a signature.
   ```bash
   cosign verify ghcr.io/example/api:1.0 --certificate-identity-regexp='.*' --certificate-oidc-issuer-regexp='.*'
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| All creates fail | A webhook with `Fail` is down | Restore the webhook or change the policy. |
| Valid policy is rejected | A rule matches too many resources | Narrow the `rules` list. |
| Timeout on create | Webhook is slow or unreachable | Raise the timeout and check the service. |
| `x509` error | The `caBundle` does not match | Update the CA bundle. |
| Unsigned image runs | No image policy | Add a verify policy and test it. |

## 9. Best practices

1. Run policy webhooks with two or more replicas.
2. Start policies in audit mode.
3. Pin images by digest.
4. Sign images in CI and verify them in the cluster.
5. Keep a `failurePolicy: Ignore` path for non-critical policies.

## 10. Related topics

- [API server](../01-architecture/02-api-server.md)
- [Secrets](../03-configuration/02-secrets.md)
- [Pod security and context](03-pod-security-context.md)
- [GitOps](../09-ecosystem/03-gitops.md)

## 11. Check yourself

1. Which webhook type can change an object?
2. What does `failurePolicy: Fail` do when the webhook is down?
3. Which value proves the publisher of an image?
4. What is an SBOM?
5. Why pin an image by digest?

<details>
<summary>Answers</summary>

1. A mutating webhook.
2. It rejects every matching request.
3. A signature.
4. A list of the components inside an image.
5. A digest cannot change, but a tag can.

</details>

## 12. Quick reference

```bash
kubectl get validatingwebhookconfiguration
kubectl get mutatingwebhookconfiguration
kubectl get clusterpolicy -A              # Policy engine objects
kubectl get policyreport -A               # Results
cosign verify IMAGE                       # Signature check
crane digest IMAGE                        # Digest
```

| Setting | Values |
|---------|--------|
| `failurePolicy` | `Fail` or `Ignore` |
| `sideEffects` | `None`, `NoneOnDryRun` |
| `admissionReviewVersions` | `v1`, `v1beta1` |
| `matchPolicy` | `Equivalent` or `Exact` |
