# Professional Project Portfolio - Expert Level

## Overview
This repository contains **6 expert-level professional projects** covering various technology stacks, architectures, and domains. Each project is designed to demonstrate mastery of modern software development practices and can be showcased in a professional portfolio.

## Project Structure

### 📦 Project 1: Distributed Task Queue System
**Tech:** Go + Redis + PostgreSQL + Docker + Kubernetes  
**Location:** `project-1/`

A distributed task queue system similar to Celery, built from scratch. Demonstrates:
- Concurrent programming with Go routines
- Redis-backed message queuing
- Fault tolerance and retry mechanisms
- Docker containerization and Kubernetes orchestration
- Real-time monitoring with Prometheus + Grafana

**Key Files:**
- `cmd/api/main.go` - HTTP API endpoint
- `shared/redis.go` - Redis integration
- `docker/` - Docker configuration

### 🤖 Project 2: AI-Powered Content Platform
**Tech:** Next.js 16 + TypeScript + Multi-provider AI (Ollama, Pollinations, Gemini, Groq, OpenRouter, Mistral, Cohere, Together, HuggingFace, OpenAI, Anthropic, DeepSeek, xAI)  
**Location:** `project-2/`

A full-stack SaaS platform for AI-generated content. Demonstrates:
- Modern Next.js 16 App Router with Server Components
- TypeScript end-to-end type safety
- **Multi-provider AI router** (`src/lib/ai-providers.ts`) with `provider="auto"` free-first
- **Free providers**: Ollama local + Pollinations no-key; **Free tiers**: Gemini/Groq/OpenRouter/Mistral/Cohere/Together/HuggingFace; **Paid**: OpenAI/Anthropic/DeepSeek/xAI; offline sample fallback
- `GET/POST /api/generate`; `.env.example` template (all keys optional; free providers work without keys)
- Stripe payment processing ready
- Responsive design with Tailwind CSS

**Key Files:**
- `package.json` - Dependencies config
- `src/app/page.tsx` - Home page + provider selection
- `src/app/api/generate/route.ts` - AI provider API
- `src/lib/ai-providers.ts` - Multi-provider router
- `.env.example` - Provider env template
- `tailwind.config.js` - Styling config

### 🎮 Project 3: Multiplayer Real-time Strategy Game
**Tech:** Godot 4 + GDScript + Firebase  
**Location:** `project-3/`

A multiplayer strategy game with real-time networking. Demonstrates:
- Godot 4 game engine features
- NetPackage multiplayer networking
- Resource management and building systems
- Ranking and leaderboard systems
- Save/load game state persistence

**Key Files:**
- `project.godot` - Project configuration
- `scenes/player.gd` - Player scene script
- Godot project setup

### 📊 Project 4: Real-time Anomaly Detection System
**Tech:** Python + Kafka + Scikit-learn + Streamlit  
**Location:** `project-4/`

A real-time data streaming and anomaly detection system. Demonstrates:
- Apache Kafka event streaming pipeline
- Machine Learning model deployment (Isolation Forest)
- Interactive Streamlit dashboard
- Redis for result storage
- Plotly interactive visualizations

**Key Files:**
- `requirements.txt` - Python dependencies
- `app.py` - Main application with live detection
- Streamlit dashboard with real-time charts

### 🔐 Project 5: Encrypted Messaging Platform
**Tech:** React + Web Crypto API + Diffie-Hellman  
**Location:** `project-5/`

A privacy-focused messaging platform with end-to-end encryption. Demonstrates:
- End-to-End Encryption (E2EE) implementation
- Web Crypto API for browser-based cryptography
- Diffie-Hellman key exchange protocol
- Self-destructing messages feature
- Signal-inspired verification system

**Key Files:**
- `src/App.tsx` - Main application component
- Web Crypto API integration
- AES-GCM encryption implementation

### 🏗️ Project 6: Containerized Micro-Services Platform
**Tech:** Docker + Docker Compose + Kubernetes + Prometheus  
**Location:** `project-6/`

A complete micro-services platform with monitoring and orchestration. Demonstrates:
- Multi-stage Docker builds for optimization
- Docker Compose for local development
- Kubernetes deployment manifests
- Service discovery and communication
- Monitoring stack (Prometheus + Grafana + Loki)
- CI/CD pipeline readiness

**Key Files:**
- `docker-compose.yml` - Full platform orchestration
- `services/auth/Dockerfile` - Auth service container
- `services/api/main.py` - FastAPI micro-service
- `monitoring/` - Observability configuration

## Quick Start Guide

### Running Individual Projects

**Project 1 (Task Queue):**
```bash
cd project-1
go mod download
go run cmd/api/main.go
# Or: docker-compose up -d
# Then: http://localhost:8080/tasks
```

**Project 2 (AI Platform):**
```bash
cd project-2
pnpm install
pnpm dev
# Then: http://localhost:3000
```

**Project 3 (Game):**
```bash
# Open in Godot 4 editor
# Or: godot --headless project-3/project.godot --export "PC"
```

**Project 4 (Anomaly Detection):**
```bash
cd project-4
pip install -r requirements.txt
streamlit run app.py
# Then: http://localhost:8501
```

**Project 5 (Messaging):**
```bash
cd project-5
pnpm install
pnpm dev
# Then: http://localhost:3000
```

**Project 6 (Micro-Services):**
```bash
cd project-6
docker-compose up -d
# Monitoring: http://localhost:3000 (Grafana), http://localhost:9090 (Prometheus)
```

## Portfolio Value

Each project is designed to:

✅ **Showcase Production-Ready Code** - Not toy projects, but real applications  
✅ **Demonstrate Full-Stack Capabilities** - Frontend, backend, database, DevOps  
✅ **Highlight Specific Expertise** - Concurrency, AI, security, games, DevOps, etc.  
✅ **Include Documentation** - Comprehensive README with setup instructions  
✅ **Deployable to Production** - Each project can run in Docker/Kubernetes  
✅ **Modern Tech Stack** - Latest versions and best practices  
✅ **Scalable Architecture** - Designed to grow from MVP to production  

## Progression Path

**Start with Project 1** to learn distributed systems fundamentals.  
**Add Project 2** to demonstrate full-stack SaaS capabilities.  
**Include Project 3** for game development and real-time networking.  
**Complement with Project 4** for data engineering and ML skills.  
**Show security expertise** with Project 5.  
**Complete the set** with Project 6 for DevOps and infrastructure.

## Contributing

Each project follows best practices:
- Comprehensive README documentation
- Environment variable configuration (.env.example)
- Health check endpoints
- Error handling and logging
- Type safety where applicable
- Container readiness

## License

Each project is open source and available under the MIT License (or specify your preference).

---

*Built with ❤️ for demonstrating expert-level software development skills.*