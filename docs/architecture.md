# SCORPIUS Project Structure

> Version: 0.2  
> Language: Rust  
> Project: SCORPIUS Compiler and Runtime

## 1. 项目目录结构

第一版采用模块化 Rust 工程结构。

```text
scorpius/
├── Cargo.toml
├── Cargo.lock
├── README.md
│
├── docs/
│   ├── language-design.md
│   ├── development-roadmap.md
│   └── architecture.md
│
├── src/
│   ├── main.rs
│   ├── lib.rs
│   │
│   ├── core/
│   │   ├── mod.rs
│   │   ├── span.rs
│   │   └── source.rs
│   │
│   ├── lexer/
│   │   ├── mod.rs
│   │   ├── lexer.rs
│   │   └── token.rs
│   │
│   ├── parser/
│   │   ├── mod.rs
│   │   └── parser.rs
│   │
│   ├── ast/
│   │   ├── mod.rs
│   │   ├── expr.rs
│   │   ├── stmt.rs
│   │   ├── decl.rs
│   │   └── types.rs
│   │
│   ├── semantic/
│   │   ├── mod.rs
│   │   ├── resolver.rs
│   │   ├── symbol_table.rs
│   │   └── type_checker.rs
│   │
│   ├── ir/
│   │   ├── mod.rs
│   │   ├── ir.rs
│   │   ├── instruction.rs
│   │   └── builder.rs
│   │
│   ├── codegen/
│   │   ├── mod.rs
│   │   ├── codegen.rs
│   │   ├── target.rs
│   │   └── linker.rs
│   │
│   ├── runtime/
│   │   ├── mod.rs
│   │   ├── allocator.rs
│   │   ├── object.rs
│   │   ├── heap.rs
│   │   ├── roots.rs
│   │   └── gc/
│   │       ├── mod.rs
│   │       ├── collector.rs
│   │       ├── mark.rs
│   │       └── sweep.rs
│   │
│   ├── stdlib/
│   │   ├── mod.rs
│   │   ├── io.rs
│   │   ├── string.rs
│   │   ├── math.rs
│   │   ├── file.rs
│   │   └── collection.rs
│   │
│   ├── diagnostics/
│   │   ├── mod.rs
│   │   └── diagnostic.rs
│   │
│   └── cli/
│       ├── mod.rs
│       └── args.rs
│
├── tests/
│   ├── lexer_tests.rs
│   ├── parser_tests.rs
│   ├── semantic_tests.rs
│   ├── codegen_tests.rs
│   └── runtime_tests.rs
│
└── examples/
    ├── hello.sc
    └── arithmetic.sc
```

以上是目标结构，不要求第一天就创建所有文件。应当在对应阶段真正需要时再增加模块。

## 2. 模块职责

### 2.1 core

存放编译器各模块共享的基础结构。

| 文件 | 职责 |
|---|---|
| span.rs | 源代码位置范围 |
| source.rs | 源代码管理 |

### 2.2 lexer

负责词法分析。

主要职责：

- 读取源代码。
- 识别关键字。
- 识别标识符。
- 识别字面量。
- 识别运算符。
- 生成 Token。
- 报告词法错误。

### 2.3 parser

负责语法分析。

主要职责：

- 接收 Token。
- 根据语法规则解析程序。
- 构建 AST。
- 报告语法错误。

### 2.4 ast

存放抽象语法树的数据结构。

主要划分：

| 文件 | 职责 |
|---|---|
| expr.rs | 表达式节点 |
| stmt.rs | 语句节点 |
| decl.rs | 函数和变量等声明节点 |
| types.rs | 语言类型表示 |

### 2.5 semantic

负责语义分析。

主要职责：

- 作用域管理。
- 符号解析。
- 变量声明检查。
- 函数检查。
- 静态类型检查。
- 类型兼容性检查。

### 2.6 ir

存放编译器内部表示。

主要职责：

- 定义 IR 数据结构。
- 表达运算和控制流程。
- 将 AST 转换为 IR。
- 验证 IR 的合法性。

IR 是编译器内部结构，不是用户程序执行的字节码。

### 2.7 codegen

负责原生代码生成和链接。

主要职责：

- 管理目标平台配置。
- 将 IR 转换为目标代码。
- 生成目标文件。
- 处理链接过程。
- 将 Runtime 和标准库组件链接到程序。

具体后端实现方式暂不确定，可以在开发到这一阶段后评估 LLVM 等方案。

### 2.8 runtime

负责 SCORPIUS 程序运行时所需的底层支持。

主要职责：

- 内存分配。
- 堆管理。
- 对象管理。
- 对象引用信息。
- GC Roots 管理。
- 垃圾回收。
- 内存释放与复用。

建议划分：

| 文件 | 职责 |
|---|---|
| allocator.rs | 内存分配接口 |
| object.rs | 对象布局和对象元信息 |
| heap.rs | 堆管理 |
| roots.rs | GC Roots 管理 |
| gc/collector.rs | GC 流程协调 |
| gc/mark.rs | 标记阶段 |
| gc/sweep.rs | 清扫阶段 |

Runtime 是独立的底层支持模块，不负责执行字节码，不负责实现面向用户的文件、网络和字符串业务功能。

### 2.9 stdlib

负责提供面向 SCORPIUS 用户的基础功能。

主要模块：

- IO。
- String。
- Math。
- File。
- Collection。

标准库可以调用 Runtime 的内存管理接口，但不负责实现垃圾回收。

### 2.10 diagnostics

统一管理错误和诊断信息。

主要职责：

- 词法错误。
- 语法错误。
- 语义错误。
- 类型错误。
- 编译错误。
- 错误位置和上下文信息。

### 2.11 cli

负责命令行入口和参数处理。

第一版计划支持：

```bash
scorpius build hello.sc
scorpius run hello.sc
```

其中 `run` 的含义是先编译生成原生可执行文件，再启动该程序，而不是通过解释器或虚拟机执行。

具体命令参数和输出目录后续确定。

## 3. 模块依赖关系

```text
              CLI
               |
               v
            Compiler
               |
     +---------+---------+
     |         |         |
   Lexer    Parser   Diagnostics
               |
               v
              AST
               |
               v
           Semantic
               |
               v
               IR
               |
               v
            Codegen
               |
               v
        Native Executable
               |
       +-------+-------+
       |               |
    Runtime          Stdlib
       |               |
       +-------+-------+
               |
       Runtime APIs
```

这里的图表示主要模块关系，并不意味着 Runtime 和标准库必须在编译器进程中以同一种方式运行。

实际部署时，Runtime 和标准库可以通过目标文件或静态库等方式与最终程序链接。

## 4. 依赖与职责原则

1. Lexer 不依赖 Parser。
2. Parser 使用 Lexer 提供的 Token。
3. AST 不负责执行程序。
4. Semantic 负责检查 AST 的语义正确性。
5. IR 表示经过语义分析的程序。
6. Codegen 负责生成原生代码。
7. Runtime 不依赖编译器前端。
8. 标准库可以依赖 Runtime 的底层接口。
9. Runtime 不依赖标准库。
10. GC 属于 Runtime。

## 5. Rust 工程组织原则

### 5.1 模块化

每个目录通过 `mod.rs` 或模块文件管理对外接口。

避免所有实现都堆积在 `main.rs` 中。

### 5.2 错误处理

不同模块可以定义内部错误类型，并在必要时转换为统一诊断信息。

避免大量使用 `unwrap()` 处理正常的编译错误路径。

### 5.3 测试

每个核心模块应当有对应测试。

- Lexer：Token 输出。
- Parser：AST 结构。
- Semantic：类型和作用域检查。
- Codegen：生成目标代码并验证结果。
- Runtime：内存分配和对象管理。
- GC：可达性与回收正确性。

### 5.4 渐进式开发

不提前实现所有目录。

应先完成当前阶段所需的最小结构，等模块职责明确后再拆分文件。

## 6. 第一版明确不包含的目录

第一版不需要以下模块：

```text
interpreter/
vm/
bytecode/
```

不实现 Tree-walk Interpreter、Bytecode Compiler、Bytecode VM 或字节码执行器。

## 7. 项目结构演进原则

SCORPIUS 第一版的工程结构以编译器、Runtime 和标准库为核心。

未来如果增加新语言特性，应根据实际需求扩展模块，而不是为了预想中的功能提前建立复杂目录。

项目结构应服务于实现过程，而不是让实现过程迁就过度设计的目录结构。