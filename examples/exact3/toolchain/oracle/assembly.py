"""Common entry for transport's isolated and joined checks.

Transport puts this directory before its local assembly fallback. Use the
same assembly as the parent so its Cargo audit includes storage's imports.
"""
from production import assemble

__all__ = ['assemble']
