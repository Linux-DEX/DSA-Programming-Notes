---
title: YAML snippets
section: cheatsheets
level: Beginner
k8s_version: 1.31
tags: [kubernetes, cheatsheet, yaml]
status: draft
---

# YAML snippets

## 1. Summary

Copy-ready snippets for common Kubernetes objects. Each snippet is valid for Kubernetes 1.31. Change the names and the image tags before you apply.

## 2. Why it matters

Most manifests repeat the same fields. A correct snippet removes small errors such as a missing selector or a wrong `apiVersion`.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **`apiVersion`** | The group and version of the API. |
| **`kind`** | The object type. |
| **`metadata`** | The name, namespace, and labels. |
| **`spec`** | The desired state. |
| **`---`** | The separator between documents. |

## 4. Pod

```yaml
apiVersion: v1
kind: Pod
metadata:
  name: app
  labels:
    app: app
spec:
  containers:
    - name: app
      image: nginx:1.27
      ports:
        - containerPort: 80
      resources:
        requests:
          cpu: 100m
          memory: 64Mi
        limits:
          memory: 128Mi
```

## 5. Deployment

```yaml
apiVersion: apps/v1
kind: Deployment
metadata:
  name: app
spec:
  replicas: 2
  selector:
    matchLabels:
      app: app
  template:
    metadata:
      labels:
        app: app
    spec:
      containers:
        - name: app
          image: nginx:1.27
          readinessProbe:
            httpGet:
              path: /
              port: 80
```

## 6. Service

```yaml
apiVersion: v1
kind: Service
metadata:
  name: app
spec:
  selector:
    app: app
  ports:
    - port: 80
      targetPort: 80
```

## 7. Ingress

```yaml
apiVersion: networking.k8s.io/v1
kind: Ingress
metadata:
  name: app
spec:
  ingressClassName: nginx
  rules:
    - host: app.example.com
      http:
        paths:
          - path: /
            pathType: Prefix
            backend:
              service:
                name: app
                port:
                  number: 80
```

## 8. ConfigMap and Secret

```yaml
apiVersion: v1
kind: ConfigMap
metadata:
  name: app-config
data:
  LOG_LEVEL: info
---
apiVersion: v1
kind: Secret
metadata:
  name: app-secret
type: Opaque
stringData:
  password: change-me
```

## 9. Job and CronJob

```yaml
apiVersion: batch/v1
kind: Job
metadata:
  name: once
spec:
  template:
    spec:
      restartPolicy: Never
      containers:
        - name: task
          image: busybox:1.36
          command: ["sh", "-c", "echo done"]
---
apiVersion: batch/v1
kind: CronJob
metadata:
  name: nightly
spec:
  schedule: "0 2 * * *"
  jobTemplate:
    spec:
      template:
        spec:
          restartPolicy: OnFailure
          containers:
            - name: task
              image: busybox:1.36
              command: ["sh", "-c", "date"]
```

## 10. Storage and policy

```yaml
apiVersion: v1
kind: PersistentVolumeClaim
metadata:
  name: data
spec:
  accessModes: ["ReadWriteOnce"]
  resources:
    requests:
      storage: 10Gi
---
apiVersion: networking.k8s.io/v1
kind: NetworkPolicy
metadata:
  name: default-deny
spec:
  podSelector: {}
  policyTypes: ["Ingress", "Egress"]
---
apiVersion: policy/v1
kind: PodDisruptionBudget
metadata:
  name: app-pdb
spec:
  minAvailable: 1
  selector:
    matchLabels:
      app: app
```

## 11. Security and scaling

```yaml
apiVersion: autoscaling/v2
kind: HorizontalPodAutoscaler
metadata:
  name: app
spec:
  scaleTargetRef:
    apiVersion: apps/v1
    kind: Deployment
    name: app
  minReplicas: 2
  maxReplicas: 10
  metrics:
    - type: Resource
      resource:
        name: cpu
        target:
          type: Utilization
          averageUtilization: 70
---
apiVersion: rbac.authorization.k8s.io/v1
kind: Role
metadata:
  name: pod-reader
rules:
  - apiGroups: [""]
    resources: ["pods"]
    verbs: ["get", "list", "watch"]
```

## 12. Commands

```bash
kubectl apply -f snippet.yaml --dry-run=server   # Check first
kubectl apply -f snippet.yaml                    # Apply
kubectl diff -f snippet.yaml                     # Show the change
kubectl create -f snippet.yaml -o yaml --dry-run=client  # Generate YAML
```

## 13. Related topics

- [Pods](../02-workloads/01-pods.md)
- [Deployments](../02-workloads/03-deployments.md)
- [`kubectl` cheat sheet](kubectl.md)
- [Note template](../templates/note-template.md)
