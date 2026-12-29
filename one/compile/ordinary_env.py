"""Fixed experiment environment: discard ambient compiler and loader overrides."""
import os

BLOCKED = {'CPATH', 'C_INCLUDE_PATH', 'CPLUS_INCLUDE_PATH', 'OBJC_INCLUDE_PATH',
           'LIBRARY_PATH', 'COMPILER_PATH', 'GCC_EXEC_PREFIX', 'CFLAGS', 'CXXFLAGS',
           'CPPFLAGS', 'LDFLAGS', 'OBJCFLAGS', 'ARCHFLAGS', 'SDKROOT', 'DEVELOPER_DIR',
           'TOOLCHAINS', 'MACOSX_DEPLOYMENT_TARGET', 'PYTHONPYCACHEPREFIX',
           'PYTHONPATH', 'PYTHONHOME', 'PYTHONOPTIMIZE', 'LD_PRELOAD', 'LD_LIBRARY_PATH',
           'LD_AUDIT'}


def clean_environment(given=None):
    given = os.environ if given is None else given
    return {k: v for k, v in given.items() if k not in BLOCKED and not k.startswith(('CCC_', 'CLANG_', 'DYLD_', 'RC_'))}
