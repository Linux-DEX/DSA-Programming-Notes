---
title: Jobs and CronJobs
section: 02-workloads
level: Beginner
k8s_version: 1.31
tags: [kubernetes, workloads, jobs, batch]
status: draft
---

# Jobs and CronJobs

## 1. Summary

A `Job` runs pods until a task completes. A `CronJob` creates a `Job` on a schedule. Both use the `batch/v1` API. They suit backups, migrations, and reports, not long-running services.

## 2. Why it matters

Batch work needs a different rule from a service. A service pod must always run; a job pod must finish. The `Job` controller counts successful pods and retries failures. A wrong policy restarts work forever or stops it too early.

## 3. Key terms

| Term | Meaning |
|------|---------|
| **Completion** | The state when the required successes are reached. |
| **`completions`** | The number of successful pods that the job needs. |
| **`parallelism`** | The number of pods that run at the same time. |
| **`backoffLimit`** | The number of retries before the job fails. |
| **`restartPolicy`** | For a job pod, `Never` or `OnFailure`. |
| **`activeDeadlineSeconds`** | The total time limit for a job. |
| **`suspend`** | A field that pauses a `Job` or `CronJob`. |

## 4. How it works

The `Job` controller creates pods until the number of successful pods reaches `completions`. It keeps at most `parallelism` pods running.

If a pod fails, the controller creates a new one. After `backoffLimit` failures, the job status becomes `Failed`.

With `restartPolicy: Never`, a failed container stays in the pod, and the log is available. With `OnFailure`, the kubelet restarts the container in the same pod.

`activeDeadlineSeconds` stops a job that runs too long. The controller terminates the pods and marks the job as failed.

A `CronJob` uses a standard five-field cron expression. It creates a `Job` object at each scheduled time. `concurrencyPolicy` decides the action when the previous run is still active: `Allow`, `Forbid`, or `Replace`.

> **NOTE:** `startingDeadlineSeconds` sets how late a missed run can still start. A `CronJob` uses UTC unless you set `timeZone`.

## 5. Diagrams

```mermaid
flowchart TD
  J[Job] --> P1[Pod run 1]
  P1 -->|Failed| P2[Pod run 2]
  P2 -->|Succeeded| S[Job complete]
  J --> D{backoffLimit?}
```

The diagram shows retries until a pod succeeds or the limit is reached.

```mermaid
sequenceDiagram
  participant CJ as CronJob
  participant J as Job
  participant P as Pod
  CJ->>J: Create at schedule
  J->>P: Create pod
  P-->>J: Exit 0
  J-->>CJ: Complete
```

The sequence shows one scheduled run from start to finish.

## 6. Example

```yaml
apiVersion: batch/v1
kind: Job
metadata:
  name: migrate
spec:
  completions: 1                # One successful pod is enough
  parallelism: 1                # Run one pod at a time
  backoffLimit: 3               # Retry three times
  activeDeadlineSeconds: 600    # Stop after 10 minutes
  template:
    spec:
      restartPolicy: Never      # Keep the failed pod and its log
      containers:
        - name: migrate
          image: ghcr.io/example/app:1.0
          command: ["python", "manage.py", "migrate"]
---
apiVersion: batch/v1
kind: CronJob
metadata:
  name: backup
spec:
  schedule: "0 2 * * *"         # Every day at 02:00 UTC
  concurrencyPolicy: Forbid     # Skip a run if the last one is active
  successfulJobsHistoryLimit: 3
  failedJobsHistoryLimit: 1
  jobTemplate:
    spec:
      template:
        spec:
          restartPolicy: OnFailure
          containers:
            - name: backup
              image: ghcr.io/example/backup:1.0
```

## 7. Procedure

1. Do this: create the job (changes the cluster).
   ```bash
   kubectl apply -f job.yaml
   ```
   Expected output:
   ```
   job.batch/migrate created
   ```
2. Do this: watch the job status.
   ```bash
   kubectl get jobs -w
   ```
   Expected output: `COMPLETIONS` changes to `1/1`.
3. Do this: read the pod log.
   ```bash
   kubectl logs job/migrate
   ```
4. Do this: create a test `CronJob` and check the schedule.
   ```bash
   kubectl create cronjob hello --image=busybox:1.36 --schedule="*/1 * * * *" -- date
   kubectl get cronjob hello
   ```
5. Do this: list the jobs that the `CronJob` created.
   ```bash
   kubectl get jobs -l app=hello
   ```
6. Do this: delete the job and its pods (changes the cluster).
   ```bash
   kubectl delete job migrate
   ```

## 8. Common faults

| Symptom | Cause | Remedy |
|---------|-------|--------|
| Job is `Failed` at once | `restartPolicy: Always` | Set `Never` or `OnFailure`. |
| Job runs forever | No completion signal | Add `activeDeadlineSeconds`. |
| Many failed pods | A real error in the task | Read `kubectl logs` of a failed pod. |
| `CronJob` never runs | Bad cron expression or suspended | Check `kubectl describe cronjob`. |
| Runs are skipped | `concurrencyPolicy: Forbid` | Raise the frequency or use `Replace`. |
| Job pods are `Pending` | No node fits the requests | Lower the requests. |

## 9. Best practices

1. Set `activeDeadlineSeconds` on every job.
2. Set `backoffLimit` to a small number.
3. Make the task idempotent, because a retry can run it again.
4. Use `Forbid` for jobs that must not overlap.
5. Clean up finished jobs or set a history limit.

## 10. Related topics

- [Pods](01-pods.md)
- [Probes and lifecycle](07-probes-and-lifecycle.md)
- [Backup and upgrade](../08-operations/04-backup-upgrade.md)

## 11. Check yourself

1. Which API group do `Job` objects use?
2. Which restart policies are valid for a job pod?
3. What does `parallelism` control?
4. What does `concurrencyPolicy: Forbid` do?
5. Why must a job be idempotent?

<details>
<summary>Answers</summary>

1. `batch/v1`.
2. `Never` and `OnFailure`.
3. The number of pods that run at the same time.
4. It skips a new run while the previous run is active.
5. A retry can run the same work again.

</details>

## 12. Quick reference

```bash
kubectl get jobs                          # Job list
kubectl describe job migrate              # Events
kubectl logs job/migrate                  # Job output
kubectl create job once --image=busybox:1.36 -- echo hi  # Quick job
kubectl create cronjob c --image=busybox:1.36 --schedule="*/5 * * * *" -- date
kubectl get cronjob -o wide               # Schedules
kubectl delete job migrate                # Remove
```

| Field | Meaning |
|-------|---------|
| `spec.completions` | Successful pods needed |
| `spec.parallelism` | Pods at the same time |
| `spec.backoffLimit` | Retries |
| `spec.schedule` | Cron expression for `CronJob` |
| `spec.timeZone` | Zone for the schedule |
