this demonstrates [Tuktuk](https://github.com/helium/tuktuk) working with [MagicBlock](https://magicblock.gg) GPT Oracle.

## how it works
1. **Initialize** → creates an agent account and a GPT Oracle context.
2. **Schedule** → calls `schedule_interact` with a prompt and a **task ID**.  
   this compiles an `interact_agent` instruction and queues it into a Tuktuk task queue.
3. **Automate** → use an off‑chain cron job (e.g., `cron.ts` with `@helium/cron-sdk`) to repeatedly:
   - Call `schedule_interact` every hour, or
   - Directly queue new `interact_agent` tasks.
4. **Execution** → tuktuk crankers execute the queued `interact_agent` transaction, the GPT Oracle responds, and `callback_from_agent` processes the result.

> **Note:** For one‑off or timestamp‑based tasks, `TriggerV0::Now` or `TriggerV0::Timestamp` can be used directly inside `schedule_interact` – no cron script needed.

build and deploy to devnet:
```bash
anchor build
anchor deploy --provider.cluster devnet
```

create a task queue:

```bash
tuktuk -u <RPC_URL> task-queue create \
  --name <queue-name> \
  --capacity 10 \
  --funding-amount 100000000 \
  --queue-authority <your-wallet> \
  --crank-reward 1000001
```

## references
 
- [Tuktuk](https://github.com/helium/tuktuk)
- [MagicBlock GPT Oracle](https://docs.magicblock.gg)
