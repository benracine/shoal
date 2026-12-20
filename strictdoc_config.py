"""StrictDoc project configuration for Shoal."""

from strictdoc.core.project_config import ProjectConfig


def create_config() -> ProjectConfig:
    return ProjectConfig(
        project_title="Shoal",
        # Default screens plus req<->test source links and the matrix a reviewer opens.
        project_features=[
            "TABLE_SCREEN",
            "TRACEABILITY_SCREEN",
            "DEEP_TRACEABILITY_SCREEN",
            "SEARCH",
            "REQUIREMENT_TO_SOURCE_TRACEABILITY",
            "TRACEABILITY_MATRIX_SCREEN",
        ],
        # Canonical engineering documents, requirements, hazards and verification links.
        include_doc_paths=[
            "requirements/**",
        ],
        # Repo root is the source root so @relation markers in crates/ and scripts/
        # resolve next to the .sdoc files.
        source_root_path=".",
        include_source_paths=[
            "crates/**/*.rs",
            "scripts/**/*.py",
        ],
        exclude_source_paths=[
            "**/target/**",
            "**/node_modules/**",
            "site/dist/**",
            "output/**",
            ".git/**",
        ],
        # Matrix columns map to NPR 7150.2D SWE-052 links where we have a foothold:
        # hierarchy (higher-level <-> software), Hazard, Design, File (verification).
        traceability_matrix_relation_columns=[
            ("Parent", None),
            ("Parent", "Hazard"),
            ("Parent", "Design"),
            ("File", None),
        ],
        # Dark theme aligned with the hosted viewer and docs.
        custom_css_path="requirements/dark.css",
    )
