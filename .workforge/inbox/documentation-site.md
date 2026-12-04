# Sonvik documentation site

## Create the MkDocs documentation site

Source: product_requirements
Priority: medium
Milestone: v0.1.0
Labels: docs

Create a simple public-facing site that introduces Sonvik before directing readers to the existing documentation. Keep Markdown as the source of truth and use only MkDocs' built-in capabilities.

- [id: mkdocs-config] Add a minimal MkDocs configuration with the built-in theme and search
- [id: landing-page] Create a concise landing page from the main README's project presentation
- [id: landing-links] Link the landing page to the Spanish, English, and architecture decision documentation
- [id: spanish-first] Organize navigation with Spanish first as the canonical language
- [id: preserve-docs] Preserve the existing documentation content and directory structure
- [id: pin-mkdocs] Pin MkDocs to the current 1.x release line for reproducible builds
- [id: strict-build] Verify the site builds successfully with strict validation

## Publish the documentation with GitHub Pages

Source: product_requirements
Priority: medium
Milestone: v0.1.0
Labels: ci, docs

Publish the MkDocs site automatically on GitHub Pages without paid services or manually committed build artifacts.

- [id: pages-workflow] Add a GitHub Actions workflow that builds the site on changes to the default branch
- [id: deploy-pages] Deploy the generated static site through GitHub Pages' official actions
- [id: workflow-permissions] Grant the workflow only the permissions required for Pages deployment
- [id: ignore-build-output] Keep generated site files out of source control
- [id: readme-url] Add the public documentation URL to the repository README
- [id: verify-deployment] Verify the deployed landing page and documentation links work
