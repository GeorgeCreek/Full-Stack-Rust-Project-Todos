# Build stage
FROM rust:1.84-slim as builder

WORKDIR /app

# Install build dependencies including wasm32 target
RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    curl \
    && rm -rf /var/lib/apt/lists/* \
    && rustup target add wasm32-unknown-unknown

# Install trunk
RUN cargo install --locked trunk

# Copy manifests
COPY Cargo.toml ./
COPY Trunk.toml ./

# Copy source
COPY src ./src
COPY index.html ./

# Set API base URL for production
ENV API_BASE_URL=http://localhost:3000/api

# Build the WASM application
RUN trunk build --release

# Runtime stage - nginx to serve static files
FROM nginx:alpine

# Copy built assets from builder
COPY --from=builder /app/dist /usr/share/nginx/html

# Copy nginx config
COPY nginx.conf /etc/nginx/conf.d/default.conf

# Expose port 80
EXPOSE 80

CMD ["nginx", "-g", "daemon off;"]
