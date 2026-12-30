// What a test binary reads, written down as it reads it (item 5770).
//
// Loaded into the binary by `tools/reads.py` (DYLD_INSERT_LIBRARIES), it
// stands in front of the libc calls that take a path, the environment and a
// child process, makes the real call, and appends one row. It refuses
// nothing: a refused read reaches a test as "file missing, skipping", which
// is a green that tested nothing. `reads.py` judges the rows afterwards.
//
// A row is tab-separated: kind, pid, value, thread, name; thread and name in
// hex. A value is what the call saw at that moment (`size:mtime:inode`), so a
// file that changed under the run can be told from one that did not.
//   start     a process this library stands in; value its parent's pid, name
//             its executable
//   file      opened to be read
//   library   loaded by dyld, which opens it by itself, at the start or later
//   list      a directory opened to be listed
//   stat      asked about and there
//   absent    asked for and not there, whichever call asked
//   made      created, emptied, or renamed to by this process: from here on
//             its own work and no input
//   env       value 1 set, 0 unset (asked by the binary itself)
//   environ   the whole environment taken at once
//   child     value the child's pid; at an exec, this pid's parent with a minus
// `tools/test_reads.py` holds `nm -u` of the binaries to the calls below.
#include <copyfile.h>
#include <crt_externs.h>
#include <dirent.h>
#include <dlfcn.h>
#include <errno.h>
#include <fcntl.h>
#include <limits.h>
#include <mach-o/dyld.h>
#include <mach-o/getsect.h>
#include <pthread.h>
#include <spawn.h>
#include <stdarg.h>
#include <stdatomic.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/attr.h>
#include <sys/clonefile.h>
#include <sys/stat.h>
#include <unistd.h>

#define INTERPOSE(mine, real)                                                  \
  __attribute__((used)) static struct {                                        \
    const void *a, *b;                                                         \
  } ip_##mine __attribute__((section("__DATA,__interpose"))) = {               \
      (const void *)(uintptr_t)&mine, (const void *)(uintptr_t)&real}

extern const struct mach_header __dso_handle;
static int out = -1;
static char out_path[PATH_MAX];
static struct stat out_is;

// The record's descriptor, opened again where the process has closed it or
// put another file in its place: a forked child closes all it was not given.
static int record(void) {
  struct stat s;
  if (out >= 0 && fstat(out, &s) == 0 && s.st_ino == out_is.st_ino && s.st_dev == out_is.st_dev) return out;
  int fd = open(out_path, O_WRONLY | O_CREAT | O_APPEND | O_CLOEXEC, 0644);
  if (fd < 0) return -1;
  // Out of the way of a child that renumbers the low ones.
  int high = fcntl(fd, F_DUPFD_CLOEXEC, 200);
  if (high >= 0) close(fd);
  out = high >= 0 ? high : fd;
  fstat(out, &out_is);
  return out;
}

static void lost(void) {
  static const char said[] = "reads recorder: a row could not be written\n";
  write(2, said, sizeof said - 1);
  _exit(125);
}
static uintptr_t code_from, code_to;

// Rows already written, by hash. No lock: a child between fork and exec
// calls through here, and a lock another thread held would never open.
#define SLOTS (1u << 20)
static _Atomic uint64_t seen[SLOTS];

static uint64_t mix(uint64_t h, const char *s) {
  for (; *s; s++) h = (h ^ (unsigned char)*s) * 1099511628211ull;
  return (h ^ 0xff) * 1099511628211ull;
}

static int fresh(uint64_t h) {
  if (!h) h = 1;
  for (uint32_t i = 0; i < SLOTS; i++) {
    _Atomic uint64_t *slot = &seen[(h + i) & (SLOTS - 1)];
    uint64_t was = 0;
    if (atomic_compare_exchange_strong(slot, &was, h)) return 1;
    if (was == h) return 0;
  }
  return 1;
}

static char *hexed(char *to, const char *end, const char *s) {
  static const char d[] = "0123456789abcdef";
  for (; *s && to + 2 < end; s++) {
    *to++ = d[(unsigned char)*s >> 4];
    *to++ = d[*s & 15];
  }
  return to;
}

// The test a thread works for: its own name where libtest's main thread made
// it, else the test of the thread that did, handed down at the creation.
static __thread char owed[64];

static void reader(char *to, size_t size) {
  if (owed[0]) strlcpy(to, owed, size);
  else pthread_getname_np(pthread_self(), to, size);
}

struct begun {
  void *(*run)(void *);
  void *with;
  char owed[64];
};

static void *begin_thread(void *given) {
  struct begun b = *(struct begun *)given;
  free(given);
  strlcpy(owed, b.owed, sizeof owed);
  return b.run(b.with);
}

static int my_pthread_create(pthread_t *made, const pthread_attr_t *a, void *(*run)(void *), void *with) {
  struct begun *b = pthread_main_np() ? NULL : calloc(1, sizeof *b);
  if (!b) return pthread_create(made, a, run, with);
  b->run = run;
  b->with = with;
  reader(b->owed, sizeof b->owed);
  int r = pthread_create(made, a, begin_thread, b);
  if (r) free(b);
  return r;
}
INTERPOSE(my_pthread_create, pthread_create);

static void row(const char *kind, const char *value, const char *name, int once) {
  if (!out_path[0]) return;
  char thread[64] = "";
  reader(thread, sizeof thread);
  if (once && !fresh(mix(mix(mix(mix(14695981039346656037ull, kind), value), name), thread))) return;
  char line[4 * PATH_MAX];
  int n = snprintf(line, 256, "%s\t%d\t%s\t", kind, getpid(), value);
  char *at = hexed(line + n, line + 512, thread);
  *at++ = '\t';
  at = hexed(at, line + sizeof line - 2, name);
  *at++ = '\n';
  // One write a row: O_APPEND keeps rows of several processes whole. A row
  // that cannot be written is a read nobody hears of, so the run stops.
  if (write(record(), line, (size_t)(at - line)) != at - line) lost();
}

// `path` made absolute, against `dir` or the working directory.
static const char *whole(int dir, const char *path, char *room) {
  if (!path) return "";
  if (path[0] == '/') return path;
  if (dir == AT_FDCWD) {
    if (!getcwd(room, PATH_MAX)) return path;
  } else if (fcntl(dir, F_GETPATH, room) < 0) {
    return path;
  }
  strlcat(room, "/", 2 * PATH_MAX);
  strlcat(room, path, 2 * PATH_MAX);
  return room;
}

static void stamp(char *value, size_t size, const struct stat *s) {
  snprintf(value, size, "%lld:%lld.%09ld:%llu", (long long)s->st_size, (long long)s->st_mtimespec.tv_sec,
           s->st_mtimespec.tv_nsec, (unsigned long long)s->st_ino);
}

static int missing(int e) { return e == ENOENT || e == ENOTDIR; }

// A call that asked about `path`: there, not there, or refused. A file that
// was listed as a directory is there.
static void asked(int dir, const char *path, int failed, int e) {
  char room[2 * PATH_MAX];
  struct stat s;
  if (!path || !*path) return;
  if (!failed) row("stat", "-", whole(dir, path, room), 1);
  else if (missing(e) && !(e == ENOTDIR && fstatat(dir, path, &s, AT_SYMLINK_NOFOLLOW) == 0)) row("absent", "-", whole(dir, path, room), 1);
  else {
    char value[32];
    snprintf(value, sizeof value, "errno%d", e);
    row("stat", value, whole(dir, path, room), 1);
  }
}

static void made(int dir, const char *path) {
  char room[2 * PATH_MAX];
  if (path) row("made", "-", whole(dir, path, room), 1);
}

// An open's row. `was` is whether the path stood before an O_CREAT.
static void opened(int dir, const char *path, int flags, int fd, int e, int was) {
  char room[2 * PATH_MAX], value[96];
  struct stat s;
  if (!path) return;
  int writes = (flags & O_ACCMODE) != O_RDONLY;
  if (fd < 0) {
    asked(dir, path, 1, e);
    return;
  }
  const char *name = whole(dir, path, room);
  if ((flags & O_CREAT) && !was) {
    row("absent", "-", name, 1);
    row("made", "-", name, 1);
    return;
  }
  if (flags & O_TRUNC) {
    row("made", "-", name, 1);
    return;
  }
  if (writes && (flags & O_ACCMODE) == O_WRONLY) {
    // Appended to: what it held was not read, that it stood was seen.
    row("stat", "-", name, 1);
    return;
  }
  if (fstat(fd, &s) == 0) stamp(value, sizeof value, &s);
  else strlcpy(value, "-", sizeof value);
  row(fstat(fd, &s) == 0 && S_ISDIR(s.st_mode) ? "list" : "file", value, name, 1);
}

static int stood(int dir, const char *path, int flags) {
  struct stat s;
  return !(flags & O_CREAT) || (path && fstatat(dir, path, &s, 0) == 0);
}

static int my_open(const char *path, int flags, ...) {
  va_list ap;
  va_start(ap, flags);
  int mode = (flags & O_CREAT) ? va_arg(ap, int) : 0;
  va_end(ap);
  int was = stood(AT_FDCWD, path, flags);
  int fd = open(path, flags, mode), e = errno;
  opened(AT_FDCWD, path, flags, fd, e, was);
  errno = e;
  return fd;
}
INTERPOSE(my_open, open);

static int my_openat(int dir, const char *path, int flags, ...) {
  va_list ap;
  va_start(ap, flags);
  int mode = (flags & O_CREAT) ? va_arg(ap, int) : 0;
  va_end(ap);
  int was = stood(dir, path, flags);
  int fd = openat(dir, path, flags, mode), e = errno;
  opened(dir, path, flags, fd, e, was);
  errno = e;
  return fd;
}
INTERPOSE(my_openat, openat);

static FILE *my_fopen(const char *path, const char *mode) {
  int flags = strchr(mode, '+') ? O_RDWR : mode[0] == 'r' ? O_RDONLY : O_WRONLY;
  if (mode[0] == 'w') flags |= O_CREAT | O_TRUNC;
  if (mode[0] == 'a') flags |= O_CREAT;
  int was = stood(AT_FDCWD, path, flags);
  FILE *f = fopen(path, mode);
  int e = errno;
  opened(AT_FDCWD, path, flags, f ? fileno(f) : -1, e, was);
  errno = e;
  return f;
}
INTERPOSE(my_fopen, fopen);

static DIR *my_opendir(const char *path) {
  DIR *d = opendir(path);
  int e = errno;
  opened(AT_FDCWD, path, O_RDONLY, d ? dirfd(d) : -1, e, 1);
  errno = e;
  return d;
}
INTERPOSE(my_opendir, opendir);

static int my_stat(const char *path, struct stat *s) {
  int r = stat(path, s), e = errno;
  asked(AT_FDCWD, path, r, e);
  errno = e;
  return r;
}
INTERPOSE(my_stat, stat);

static int my_lstat(const char *path, struct stat *s) {
  int r = lstat(path, s), e = errno;
  asked(AT_FDCWD, path, r, e);
  errno = e;
  return r;
}
INTERPOSE(my_lstat, lstat);

static int my_fstatat(int dir, const char *path, struct stat *s, int flag) {
  int r = fstatat(dir, path, s, flag), e = errno;
  asked(dir, path, r, e);
  errno = e;
  return r;
}
INTERPOSE(my_fstatat, fstatat);

static int my_access(const char *path, int mode) {
  int r = access(path, mode), e = errno;
  asked(AT_FDCWD, path, r, e);
  errno = e;
  return r;
}
INTERPOSE(my_access, access);

static int my_faccessat(int dir, const char *path, int mode, int flag) {
  int r = faccessat(dir, path, mode, flag), e = errno;
  asked(dir, path, r, e);
  errno = e;
  return r;
}
INTERPOSE(my_faccessat, faccessat);

static ssize_t my_readlink(const char *path, char *to, size_t size) {
  ssize_t r = readlink(path, to, size);
  int e = errno;
  asked(AT_FDCWD, path, r < 0, e);
  errno = e;
  return r;
}
INTERPOSE(my_readlink, readlink);

static ssize_t my_readlinkat(int dir, const char *path, char *to, size_t size) {
  ssize_t r = readlinkat(dir, path, to, size);
  int e = errno;
  asked(dir, path, r < 0, e);
  errno = e;
  return r;
}
INTERPOSE(my_readlinkat, readlinkat);

static char *my_realpath(const char *path, char *to) {
  char *r = realpath(path, to);
  int e = errno;
  asked(AT_FDCWD, path, !r, e);
  errno = e;
  return r;
}
INTERPOSE(my_realpath, realpath);

static int my_getattrlist(const char *path, void *list, void *buf, size_t size, unsigned long options) {
  int r = getattrlist(path, list, buf, size, (unsigned int)options), e = errno;
  asked(AT_FDCWD, path, r, e);
  errno = e;
  return r;
}
INTERPOSE(my_getattrlist, getattrlist);

// A copy reads its source and makes its target.
static int my_fclonefileat(int from, int dir, const char *to, uint32_t flags) {
  int r = fclonefileat(from, dir, to, flags), e = errno;
  if (!r) made(dir, to);
  errno = e;
  return r;
}
INTERPOSE(my_fclonefileat, fclonefileat);

static void copied(const char *from, const char *to, int r) {
  int fd = open(from, O_RDONLY | O_CLOEXEC);
  opened(AT_FDCWD, from, O_RDONLY, fd, errno, 1);
  if (fd >= 0) close(fd);
  if (!r) made(AT_FDCWD, to);
}

static int my_clonefile(const char *from, const char *to, uint32_t flags) {
  int r = clonefile(from, to, flags), e = errno;
  copied(from, to, r);
  errno = e;
  return r;
}
INTERPOSE(my_clonefile, clonefile);

static int my_copyfile(const char *from, const char *to, copyfile_state_t state, copyfile_flags_t flags) {
  int r = copyfile(from, to, state, flags), e = errno;
  if (from) copied(from, to, r);
  errno = e;
  return r;
}
INTERPOSE(my_copyfile, copyfile);

// A file moved into place carries what it held: its old name's row says
// whether that was this run's work.
static void moved(int a, const char *from, int b, const char *to, int r, int e) {
  asked(a, from, r, e);
  if (!r) made(b, to);
}

static int my_rename(const char *from, const char *to) {
  int r = rename(from, to), e = errno;
  moved(AT_FDCWD, from, AT_FDCWD, to, r, e);
  errno = e;
  return r;
}
INTERPOSE(my_rename, rename);

static int my_renameat(int a, const char *from, int b, const char *to) {
  int r = renameat(a, from, b, to), e = errno;
  moved(a, from, b, to, r, e);
  errno = e;
  return r;
}
INTERPOSE(my_renameat, renameat);

static int my_linkat(int a, const char *from, int b, const char *to, int flag) {
  int r = linkat(a, from, b, to, flag), e = errno;
  moved(a, from, b, to, r, e);
  errno = e;
  return r;
}
INTERPOSE(my_linkat, linkat);

static int my_link(const char *from, const char *to) {
  int r = link(from, to), e = errno;
  moved(AT_FDCWD, from, AT_FDCWD, to, r, e);
  errno = e;
  return r;
}
INTERPOSE(my_link, link);

static int my_symlink(const char *from, const char *to) {
  int r = symlink(from, to), e = errno;
  if (!r) made(AT_FDCWD, to);
  errno = e;
  return r;
}
INTERPOSE(my_symlink, symlink);

static int my_mkdir(const char *path, mode_t mode) {
  int r = mkdir(path, mode), e = errno;
  if (!r) made(AT_FDCWD, path);
  else if (e == EEXIST) asked(AT_FDCWD, path, 0, 0);
  errno = e;
  return r;
}
INTERPOSE(my_mkdir, mkdir);

static char *my_mkdtemp(char *path) {
  char *r = mkdtemp(path);
  int e = errno;
  if (r) made(AT_FDCWD, r);
  errno = e;
  return r;
}
INTERPOSE(my_mkdtemp, mkdtemp);

static int my_mkstemp(char *path) {
  int r = mkstemp(path), e = errno;
  if (r >= 0) made(AT_FDCWD, path);
  errno = e;
  return r;
}
INTERPOSE(my_mkstemp, mkstemp);

// Only what the binary itself asks: the system's libraries ask for dozens of
// their own switches, and those come with the system.
// Its code's bounds are read once: a replay asks for a variable on every tick,
// and `dladdr` there took a 247 s test to 830.
static int by_the_binary(void *from) {
  return (uintptr_t)from >= code_from && (uintptr_t)from < code_to;
}

static char *my_getenv(const char *name) {
  char *r = getenv(name);
  if (by_the_binary(__builtin_return_address(0))) row("env", r ? "1" : "0", name, 1);
  return r;
}
INTERPOSE(my_getenv, getenv);

static char ***my_environ(void) {
  if (by_the_binary(__builtin_return_address(0))) row("environ", "-", "", 1);
  return _NSGetEnviron();
}
INTERPOSE(my_environ, _NSGetEnviron);

static void child(pid_t pid, const char *path, char *const argv[]) {
  char name[2 * PATH_MAX], value[32];
  strlcpy(name, path ? path : "", sizeof name);
  for (int i = 1; argv && argv[0] && argv[i] && i < 12; i++) {
    strlcat(name, "\x1f", sizeof name);
    strlcat(name, argv[i], sizeof name);
  }
  snprintf(value, sizeof value, "%d", pid ? pid : -getppid());
  row("child", value, name, 0);
}

static int my_posix_spawn(pid_t *pid, const char *path, const posix_spawn_file_actions_t *a,
                          const posix_spawnattr_t *t, char *const argv[], char *const envp[]) {
  pid_t mine = 0;
  int r = posix_spawn(&mine, path, a, t, argv, envp), e = errno;
  if (!r) child(mine, path, argv);
  else asked(AT_FDCWD, path, 1, r);
  if (pid) *pid = mine;
  errno = e;
  return r;
}
INTERPOSE(my_posix_spawn, posix_spawn);

static int my_posix_spawnp(pid_t *pid, const char *path, const posix_spawn_file_actions_t *a,
                           const posix_spawnattr_t *t, char *const argv[], char *const envp[]) {
  pid_t mine = 0;
  int r = posix_spawnp(&mine, path, a, t, argv, envp), e = errno;
  if (!r) child(mine, path, argv);
  else asked(AT_FDCWD, path, 1, r);
  if (pid) *pid = mine;
  errno = e;
  return r;
}
INTERPOSE(my_posix_spawnp, posix_spawnp);

// An exec that works never returns, so its row is written before it.
static int my_execve(const char *path, char *const argv[], char *const envp[]) {
  child(0, path, argv);
  return execve(path, argv, envp);
}
INTERPOSE(my_execve, execve);

static int my_execv(const char *path, char *const argv[]) {
  child(0, path, argv);
  return execv(path, argv);
}
INTERPOSE(my_execv, execv);

static int my_execvp(const char *path, char *const argv[]) {
  child(0, path, argv);
  return execvp(path, argv);
}
INTERPOSE(my_execvp, execvp);

// dyld says what it loads and asks nobody for it: called for every image that
// is in already, then for each as it comes. The shared cache is the system's.
static void loaded(const struct mach_header *image, intptr_t slide) {
  Dl_info told;
  struct stat s;
  char value[96] = "-";
  (void)slide;
  if ((image->flags & MH_DYLIB_IN_CACHE) || image->filetype == MH_EXECUTE) return;
  if (!dladdr(image, &told) || !told.dli_fname) return;
  if (told.dli_fbase == (const void *)&__dso_handle) return;
  if (stat(told.dli_fname, &s) == 0) stamp(value, sizeof value, &s);
  row("library", value, told.dli_fname, 1);
}

// A library that is not there loads nothing, and a caller may go on without
// it. The call is a jump: dyld reads the return address for the caller's own
// search paths, and this library's must not stand in for it.
static void *my_dlopen(const char *path, int mode) {
  struct stat s;
  if (path && path[0] == '/' && lstat(path, &s) != 0) asked(AT_FDCWD, path, 1, errno);
  __attribute__((musttail)) return dlopen(path, mode);
}
INTERPOSE(my_dlopen, dlopen);

__attribute__((constructor)) static void begin(void) {
  unsigned long size = 0;
  code_from = (uintptr_t)getsegmentdata(_NSGetMachExecuteHeader(), "__TEXT", &size);
  code_to = code_from + size;
  const char *to = getenv("ATTRITION_READS_TO");
  if (!to) return;
  strlcpy(out_path, to, sizeof out_path);
  if (record() < 0) lost();
  char self[PATH_MAX] = "";
  uint32_t room = sizeof self;
  _NSGetExecutablePath(self, &room);
  char parent[32];
  snprintf(parent, sizeof parent, "%d", getppid());
  row("start", parent, self, 0);
  _dyld_register_func_for_add_image(loaded);
}
