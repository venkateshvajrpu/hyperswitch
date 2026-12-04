---
description: Locate Hyperswitch's connector-selection call-site and wire in cost-aware routing
---
Use the Explore sub-agent to find the exact function where Hyperswitch decides which connector/PSP a
payment is routed to. Read the real code first — do not invent types or APIs. Then use the Plan sub-agent
to propose the minimal change that calls cost_aware_routing::decide() at that seam and logs the RoutingTrace
as JSON. Show me the plan before editing.
