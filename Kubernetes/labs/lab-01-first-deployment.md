---
title: "Lab 01: first deployment"
section: labs
level: Beginner
k8s_version: 1.31
tags: [kubernetes, lab, deployment, practice]
status: draft
---

# Lab 01: first deployment

## 1. Summary

In this lab you create a namespace, deploy an application, expose it with a `Service`, and scale it. You then break one pod on purpose and watch the controller repair it. The lab takes about 30 minutes.

## 2. Why it matters

Reading about controllers is not the same as watching one work. This lab shows the objects that a `Deployment` creates and how fast the cluster corrects a fault.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **Namespace** | The partition for the lab objects. |
| **`Deployment`** | The workload that you create. |
| **`Service`** | The stable address for the pods. |
| **Rollout** | The replacement of pods with a new template. |
| **Self-healing** | The replacement of a deleted pod by a controller. |

## 4. How it works

You apply manifests in order: namespace, deployment, service. The controllers create a `ReplicaSet`, which creates pods. The `Service` selector collects the ready pods as endpoints.

When you delete a pod, the `ReplicaSet` controller sees the lower count and creates a new pod.

## 5. Diagrams

```mermaid
flowchart TD
  NS[Namespace lab] --> D[Deployment]
  D --> RS[ReplicaSet]
  RS --> P1[Pod 1]
  RS --> P2[Pod 2]
  S[Service] --> P1
  S --> P2
```

The diagram shows the objects that you create and the objects that the cluster creates.

```mermaid
sequenceDiagram
  participant U as You
  participant A as API server
  participant RS as ReplicaSet
  U->>A: Delete a pod
  RS->>A: Count is low
  RS->>A: Create a new pod
  A-->>U: get pods shows a new name
```

The sequence shows the repair path that you test in step 6.

## 6. Example

Save this as `lab.yaml`:

```yaml
apiVersion: v1
kind: Namespace
metadata:
  name: lab
---
apiVersion: apps/v1
kind: Deployment
metadata:
  name: web
  namespace: lab
spec:
  replicas: 2                    # Two pods
  selector:
    matchLabels:
      app: web
  template:
    metadata:
      labels:
        app: web
    spec:
      containers:
        - name: nginx
          image: nginx:1.27
          ports:
            - containerPort: 80
          resources:
            requests:
              cpu: 100m
              memory: 64Mi
---
apiVersion: v1
kind: Service
metadata:
  name: web
  namespace: lab
spec:
  selector:
    app: web                     # Picks the two pods
  ports:
    - port: 80
      targetPort: 80
```

## 7. Procedure

1. Do this: start a local cluster (changes your computer).
   ```bash
   kind create cluster --name lab
   ```
   Expected output: `Set kubectl context to "kind-lab"`.
2. Do this: apply the manifests (changes the cluster).
   ```bash
   kubectl apply -f lab.yaml
   ```
   Expected output:
   ```
   namespace/lab created
   deployment.apps/web created
   service/web created
   ```
3. Do this: wait for the rollout.
   ```bash
   kubectl rollout status deploy/web -n lab
   ```
   Expected output: `deployment "web" successfully rolled out`.
4. Do this: check the whole object tree.
   ```bash
   kubectl get deploy,rs,pods -n lab
   ```
5. Do this: test the `Service` from a temporary pod.
   ```bash
   kubectl run curl -n lab --rm -it --image=curlimages/curl:8.10.1 --restart=Never -- \
     curl -s -o /dev/null -w "%{http_code}\n" http://web
   ```
   Expected output:
   ```
   200
   ```
6. Do this: delete one pod and watch the repair (changes the cluster).
   ```bash
   kubectl delete pod -n lab -l app=web --wait=false
   kubectl get pods -n lab -w
   ```
   Expected output: the deleted pod goes to `Terminating`, and a new pod appears.
7. Do this: update the image (changes the cluster).
   ```bash
   kubectl set image deploy/web nginx=nginx:1.27.1 -n lab
   kubectl rollout status deploy/web -n lab
   ```
8. Do this: check the revision history and roll back (changes the cluster).
   ```bash
   kubectl rollout history deploy/web -n lab
   kubectl rollout undo deploy/web -n lab
   ```
9. Do this: remove the lab (changes the cluster).
   ```bash
   kubectl delete namespace lab
   kind delete cluster --name lab
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| Pods are `Pending` | Too little memory for the local node | Reduce the requests. |
| `ImagePullBackOff` | Network or rate limit | Pull the image again or use another tag. |
| `curl` returns `000` | The `Service` has no endpoints | Check the selector and pod readiness. |
| Namespace delete hangs | A finalizer is open | Delete the remaining objects first. |
| `kind` cluster does not start | Docker is not running | Start Docker. |

## 9. Best practices

1. Always name the namespace in the commands.
2. Read the events after each step.
3. Use `kubectl get pods -w` to see the change happen.
4. Delete the lab namespace when you finish.
5. Repeat the lab with a `StatefulSet` to compare behavior.

## 10. Related topics

- [Pods](../02-workloads/01-pods.md)
- [Deployments](../02-workloads/03-deployments.md)
- [Services](../04-networking/02-services.md)
- [Managed Kubernetes and local tools](../09-ecosystem/05-managed-kubernetes-and-local-tools.md)

## 11. Check yourself

1. Which objects does the `Deployment` create?
2. Which controller repairs a deleted pod?
3. Which command shows the rollout progress?
4. Why is the `Service` selector important?
5. Which command removes every lab object?

<details>
<summary>Answers</summary>

1. A `ReplicaSet`, which creates pods.
2. The `ReplicaSet` controller.
3. `kubectl rollout status`.
4. Without a match, the `Service` has no endpoints.
5. `kubectl delete namespace lab`.

</details>

## 12. Quick reference

```bash
kind create cluster --name lab            # Start
kubectl apply -f lab.yaml                 # Create objects
kubectl get all -n lab                    # Everything
kubectl rollout status deploy/web -n lab  # Wait
kubectl get pods -n lab -w                # Watch
kubectl delete namespace lab              # Clean up
kind delete cluster --name lab            # Delete the cluster
```
