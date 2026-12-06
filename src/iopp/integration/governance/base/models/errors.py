from __future__ import annotations


class MappingError(Exception):
    """Raised from api/mapping when translation fails after tolerant DTO parse."""


class RequiredFieldMissing(MappingError):
    """Semantic field absent after tolerant provider parse."""


class SemanticMappingError(MappingError):
    """Unrecoverable translation that is not an unknown enum wire value."""


class UnsupportedVariant(MappingError):
    """Provider sent a known-but-unhandled discriminant."""