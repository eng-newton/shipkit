# REPP — Rental Estate Property Platform

REPP is a backend-first SaaS platform for landlords to manage tenants, units, rent payments, invoicing, and automated notifications (WhatsApp/SMS/email), with payment reconciliation via M-Pesa and other payment systems.

---

<<<<<<< HEAD
## 🚀 Vision
=======
# Vision
>>>>>>> main

REPP is built to:

- Replace manual rent tracking systems
- Automate invoicing and rent reminders
- Reconcile payments automatically (M-Pesa + Bank)
- Provide real-time tenant and property insights
- Scale to 200+ landlords and beyond

---

<<<<<<< HEAD
## 🧱 System Architecture
=======
# System Architecture
>>>>>>> main

REPP follows an API-first backend architecture.

---

<<<<<<< HEAD
## 🏗️ Core Modules
=======
# Core Modules
>>>>>>> main

### 1. Authentication
- Landlord registration/login
- JWT authentication
- Role-based access control (Landlord, Caretaker, Security, Tenant)

### 2. Landlord Management
- Create landlord profiles
- Attach paybill numbers
- Subscription plans (Basic / Premium)
- Multi-property support

### 3. Property & Unit Management
- Properties (buildings)
- Units (apartments/rooms)
- Occupancy tracking
- Vacancy & arrears management

### 4. Tenant Management
- Add tenants
- Assign units
- Track tenant history (occupancy logs)
- Tenant Communication Portal (messaging/notifications)

### 5. Billing & Invoicing
- Monthly invoice generation
- **Bulk invoice generation** (across multiple units/properties)
- Payment tracking
- Overdue detection
- Auto billing cycles (monthly/quarterly/yearly)
- **Penalty Management** (late fees, fines)

### 6. Payments System
- M-Pesa Paybill integration
- **Automated M-Pesa reconciliation** (match payments to invoices via reference codes)
- **Automated Bank reconciliation** (CSV/API import + matching)
- Payment matching via reference codes
- Unmatched payments queue for manual review

### 7. Subscription System
- Basic vs Premium plans
- Feature gating
- Auto-expiry and renewal

### 8. Notification Engine
- WhatsApp notifications
- SMS alerts
- Email notifications
- Payment receipts
- **Automated Rent Reminders** (customizable schedules)
- Arrears alerts

### 9. Reporting & Insights
- **Real-Time Financial Insight** (dashboard metrics)
- **Real-Time Landlord Reports** (occupancy, revenue, arrears)
- **Tenant Payment Tracking** (history and upcoming dues)
- **Vacancy & Arrears Management** (visual dashboards)

### 10. Maintenance & Lease Management
- **Maintenance Tracking & Reporting** (issue logging, status, costs)
- **Lease Management** (lease terms, renewals, expirations)

### 11. Portal Access (Role-Based)
- **Landlord Portal** – full control
- **Caretaker Portal** – day-to-day ops, maintenance, tenant requests
- **Security Portal** – visitor logs, access control, incident reporting
- **Tenant Portal** – view invoices, pay rent, raise maintenance tickets, communicate

### 12. Record-Keeping
- Full audit logs for all actions
- Tenant history, payment history, maintenance history
- Document storage (leases, receipts, contracts)

---

<<<<<<< HEAD
## 🔒 Security
=======
# Core Design Principles
>>>>>>> main

REPP implements defense-in-depth security practices:

### Authentication & Authorization
- JWT-based authentication with short-lived access tokens and refresh tokens
- Role-based access control (RBAC) for Landlord, Caretaker, Security, and Tenant roles
- Multi-factor authentication (MFA) optional for sensitive actions
- Strong password hashing using Argon2id

### Data Protection
- All sensitive data encrypted at rest (AES-256) and in transit (TLS 1.3)
- Environment variables for secrets — never hardcoded
- Database connection pooling with encrypted credentials
- Prepared statements (SQLx) to prevent SQL injection

### API Security
- Rate limiting per IP/user to prevent brute force and DoS attacks
- Input validation and sanitization on all endpoints
- CORS policies restricted to trusted frontend domains
- Request logging and monitoring for anomaly detection

### Payment Security
- No raw payment data stored — only reference IDs and hashed transaction codes
- M-Pesa integration uses secure API keys rotated regularly
- Bank reconciliation uses read-only access or encrypted file imports

### Audit & Compliance
- Full audit trail for all critical actions (login, payments, tenant changes)
- Data retention and deletion policies compliant with local laws
- Regular dependency scanning and vulnerability patching

---

<<<<<<< HEAD
## 🗄️ Database Design (PostgreSQL)
=======
# Database Design (PostgreSQL)
>>>>>>> main

Core tables:

- `landlords`
- `tenants`
- `properties`
- `units`
- `occupancy`
- `invoices`
- `payments`
- `subscriptions`
- `notifications`
- `unmatched_payments`
- `maintenance_requests`
- `leases`
- `audit_logs`

---

<<<<<<< HEAD
## ⚙️ Tech Stack
=======
# Tech Stack
>>>>>>> main

### Backend
- Rust
- Axum
- SQLx
- Tokio

### Database
- PostgreSQL

### Infrastructure
- DigitalOcean Droplet (Ubuntu 22.04)

### External APIs
- M-Pesa Daraja API
- WhatsApp Cloud API
- Africa’s Talking / Twilio
- SendGrid (optional email)
- Bank feed APIs (future)

---

## 📈 Scalability Goals

- Support 200+ landlords with multiple properties each
- Handle thousands of tenants and invoices
- Process payments in near real-time
- Maintain sub-second API response times

---

## 🧪 Future Roadmap

- Mobile apps (iOS/Android)
- OpenAPI/Swagger documentation
- Webhook support for third-party integrations
- Advanced analytics dashboard
- AI-based rent prediction and vacancy alerts