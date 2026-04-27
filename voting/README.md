# Voting Smart Contract

In the comments of `src/lib.rs`, you are going to find the vulnerable code, and above it you are going to find the well-audited one.

---

## 🧠 Mental Model While Auditing

When I started looking at this contract, I wasn’t reading it line-by-line like normal code. Instead, I approached it with a security-first mindset:

> “If I were an attacker, how would I break this?”

I focused on understanding:

* What **state exists** (polls, candidates, votes)
* Who is allowed to **modify that state**
* Whether there are **guarantees preventing misuse**

First thing what i do is look at the dependecies as older dependency and code could have some mismatch , next I split my screen to have account model on one side and instructions on the other.

---

## ❓ Questions I Asked Myself

While going through the contract, these were the core questions guiding my thinking:

### 1. Who controls this contract?

* Is there an **authority / owner**?
* Can *anyone* initialize or mutate critical state?

---

### 2. What prevents repeated actions?

* Can a user **vote multiple times**?
* Is there any **replay protection**?

---

### 3. Are accounts actually related?

* Does a candidate **belong to a specific poll**?
* Can someone pass **arbitrary accounts**?

---

### 4. Can user input be trusted?

* Are we trusting **instruction arguments blindly**?
* Or validating against **on-chain state**?

---

### 5. What are the critical state mutations?

* Where are values like:

  * vote counts
  * poll data
    being changed?

👉 These are always high-risk areas.

---

### 6. Are there time-based constraints?

* Can someone vote:

  * before the poll starts?
  * after it ends?

---

### 7. Are PDAs deterministic and safe?

* Are seeds:

  * consistent?
  * normalized?
* Can they lead to:

  * collisions?
  * duplicates?

---

## 💣 Potential Attack Vectors

Based on the above questions, here are the key ways the original contract could be exploited:

---

### 🔴 1. Infinite Voting (Vote Spam)

* No restriction per user
* Same wallet can vote unlimited times
  👉 Completely breaks the integrity of the poll

---

### 🔴 2. No Ownership / Authority Control

* Anyone can:

  * create candidates
  * modify poll behavior
    👉 No concept of “who owns the poll”

---

### 🔴 3. Candidate Injection Attack

* No validation that:

  * candidate belongs to the poll
    👉 Attacker can pass arbitrary accounts

---

### 🔴 4. Replay Attacks

* No per-user tracking
  👉 Same action can be repeated indefinitely

---

### 🟠 5. String-Based Seed Manipulation

* `"Alice"` vs `"alice"` vs `" Alice "`
  👉 Duplicate logical candidates via string tricks

---

### 🟠 6. Time Logic Issues

* Incorrect boundary checks
  👉 Voting may:
* fail at valid times
* or allow invalid execution

---

### 🟡 7. Overflow Risks

* Vote count increment without safety
  👉 Can wrap around silently in release builds

---

## 🛠️ What I Tried to Improve

While rewriting the contract, I focused on:

* Adding **authority control**
* Enforcing **strict account relationships**
* Introducing **voter tracking (anti-spam)**
* Using **deterministic PDAs**
* Ensuring **no trust in user input**
* Adding **safe arithmetic**
* Fixing **time validation**


---

## ⚠️ Note

I haven’t added any tests yet, but I will add them as soon as I get some free time 😊

The test will include :

## 🟢 1. Initialization Tests

* ✅ Initialize a poll with valid inputs
* ❌ Fail when `start >= end`
* ❌ Fail when re-initializing the same poll (same PDA)

---

## 🔐 2. Authority / Access Control Tests

* ✅ Poll creator can add candidates
* ❌ Random user cannot add candidates

---

## 🔁 3. Replay / Double Action Tests

* ✅ First vote succeeds
* ❌ Second vote from same wallet fails

---

## 🧵 4. PDA Integrity Tests

* ❌ Passing incorrect seeds should fail
* ❌ Passing wrong candidate account should fail

---

## 🔗 5. Relationship Validation Tests

* ❌ Candidate from Poll A cannot be used in Poll B
* ✅ Candidate must belong to the correct poll

---

## ⏱️ 6. Time-Based Tests

* ❌ Vote before poll start → fail
* ✅ Vote during active window → success
* ❌ Vote after poll end → fail

---

## 💣 7. Attack Simulation Tests

### 🔴 Infinite Voting Attack

* ❌ Multiple votes from same wallet should fail

### 🔴 Candidate Spoofing

* ❌ Passing random candidate account should fail

### 🔴 String Manipulation

* Test `"Alice"` vs `"alice"` vs `" Alice "`

### 🔴 Unauthorized Candidate Creation

* ❌ Non-authority cannot create candidates

---

## 📊 8. State Integrity Tests

* ✅ Vote count increments correctly
* ✅ Candidate count updates correctly
* ❌ No unintended state mutations

---

## ⚠️ 9. Edge Case Tests

* Test max string lengths (`max_len`)
* Test empty strings
* Test large poll IDs
* Test multiple candidates

---

## ⚡ 10. Multi-User Simulation Tests

* User A votes → success
* User B votes → success
* Both votes counted correctly

---

## 🧠 11. Negative Testing

* ❌ Missing accounts → fail
* ❌ Wrong signer → fail
* ❌ Incorrect PDA → fail
* ❌ Invalid account relationships → fail

---

## 🚀 Minimum Recommended Test Suite

* ✅ Initialize poll
* ✅ Add candidate
* ✅ Vote
* ❌ Prevent double voting
* ❌ Prevent unauthorized candidate creation
* ❌ Prevent voting outside time window
* ❌ Prevent invalid candidate usage


