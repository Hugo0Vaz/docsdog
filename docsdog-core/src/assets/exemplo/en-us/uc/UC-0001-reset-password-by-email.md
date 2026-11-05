---
id: UC-0001
titulo: "Reset password by e-mail"
status: aprovado
versao: 1
responsavel: "Product Team"
atores:
  primario: "User"
historias: [UH-0001]
decisoes: [ADR-0001]
---

# UC-0001 — Reset password by e-mail

## Preconditions

The user has an e-mail address registered on the platform.

## Trigger

The user selects "Forgot my password" on the login screen.

## Main flow

1. User enters the registered e-mail address.
2. System sends a password reset link to that e-mail address.
3. User opens the link and sets a new password.
4. System confirms the change and ends all active sessions.

## Alternative flows

- **1a. User also forgets which e-mail is registered:**
  1. System directs the user to contact support.

## Exceptions

- **1a. The submitted e-mail is not registered:** System replies with the same
  success message as step 2, without revealing whether the e-mail exists
  (see REQ-0005).
- **3a. Link expired or already used:** System reports that the link is no longer
  valid and offers to resend a new one.

## Postconditions

The user has a new active password and all previous sessions have been ended.
