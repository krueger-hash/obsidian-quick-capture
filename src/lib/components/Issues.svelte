<script lang="ts">
  import type { ValidationIssue } from "../types";

  let { issues }: { issues: ValidationIssue[] } = $props();
</script>

{#each issues as issue (issue.field + issue.message)}
  <div class="issue" class:warning={issue.severity === "warning"}>{issue.message}</div>
{/each}
