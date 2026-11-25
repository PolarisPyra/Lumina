
../../Margrete.exe:     file format pei-x86-64


Disassembly of section .text:

0000000140063ba0 <.text+0x62ba0>:
   140063ba0:	48 8b c4             	mov    rax,rsp
   140063ba3:	48 89 58 10          	mov    QWORD PTR [rax+0x10],rbx
   140063ba7:	48 89 70 18          	mov    QWORD PTR [rax+0x18],rsi
   140063bab:	48 89 78 20          	mov    QWORD PTR [rax+0x20],rdi
   140063baf:	55                   	push   rbp
   140063bb0:	41 54                	push   r12
   140063bb2:	41 55                	push   r13
   140063bb4:	41 56                	push   r14
   140063bb6:	41 57                	push   r15
   140063bb8:	48 8d 68 88          	lea    rbp,[rax-0x78]
   140063bbc:	48 81 ec 50 01 00 00 	sub    rsp,0x150
   140063bc3:	0f 29 70 c8          	movaps XMMWORD PTR [rax-0x38],xmm6
   140063bc7:	0f 29 78 b8          	movaps XMMWORD PTR [rax-0x48],xmm7
   140063bcb:	44 0f 29 40 a8       	movaps XMMWORD PTR [rax-0x58],xmm8
   140063bd0:	44 0f 29 48 98       	movaps XMMWORD PTR [rax-0x68],xmm9
   140063bd5:	48 8b 05 e4 dd 38 00 	mov    rax,QWORD PTR [rip+0x38dde4]        # 0x1403f19c0
   140063bdc:	48 33 c4             	xor    rax,rsp
   140063bdf:	48 89 45 00          	mov    QWORD PTR [rbp+0x0],rax
   140063be3:	48 89 4c 24 58       	mov    QWORD PTR [rsp+0x58],rcx
   140063be8:	33 c0                	xor    eax,eax
   140063bea:	0f 57 c9             	xorps  xmm1,xmm1
   140063bed:	f3 0f 7f 4d c0       	movdqu XMMWORD PTR [rbp-0x40],xmm1
   140063bf2:	48 89 45 d0          	mov    QWORD PTR [rbp-0x30],rax
   140063bf6:	48 8d 45 c0          	lea    rax,[rbp-0x40]
   140063bfa:	48 89 44 24 50       	mov    QWORD PTR [rsp+0x50],rax
   140063bff:	48 8b 01             	mov    rax,QWORD PTR [rcx]
   140063c02:	4c 8b a0 28 03 00 00 	mov    r12,QWORD PTR [rax+0x328]
   140063c09:	4c 89 64 24 70       	mov    QWORD PTR [rsp+0x70],r12
   140063c0e:	48 8b 80 30 03 00 00 	mov    rax,QWORD PTR [rax+0x330]
   140063c15:	48 89 45 88          	mov    QWORD PTR [rbp-0x78],rax
   140063c19:	4c 3b e0             	cmp    r12,rax
   140063c1c:	0f 84 e6 02 00 00    	je     0x140063f08
   140063c22:	41 bf ff ff ff 7f    	mov    r15d,0x7fffffff
   140063c28:	f2 44 0f 10 0d 47 4a 	movsd  xmm9,QWORD PTR [rip+0x334a47]        # 0x140398678
   140063c2f:	33 00 
   140063c31:	0f 57 c0             	xorps  xmm0,xmm0
   140063c34:	0f 11 45 e0          	movups XMMWORD PTR [rbp-0x20],xmm0
   140063c38:	49 8b 44 24 08       	mov    rax,QWORD PTR [r12+0x8]
   140063c3d:	48 85 c0             	test   rax,rax
   140063c40:	74 04                	je     0x140063c46
   140063c42:	f0 ff 40 08          	lock inc DWORD PTR [rax+0x8]
   140063c46:	49 8b 34 24          	mov    rsi,QWORD PTR [r12]
   140063c4a:	48 89 74 24 38       	mov    QWORD PTR [rsp+0x38],rsi
   140063c4f:	48 89 75 e0          	mov    QWORD PTR [rbp-0x20],rsi
   140063c53:	49 8b 5c 24 08       	mov    rbx,QWORD PTR [r12+0x8]
   140063c58:	48 89 5d 80          	mov    QWORD PTR [rbp-0x80],rbx
   140063c5c:	48 89 5d e8          	mov    QWORD PTR [rbp-0x18],rbx
   140063c60:	83 7e 24 0a          	cmp    DWORD PTR [rsi+0x24],0xa
   140063c64:	0f 85 e6 00 00 00    	jne    0x140063d50
   140063c6a:	83 7e 28 01          	cmp    DWORD PTR [rsi+0x28],0x1
   140063c6e:	0f 85 dc 00 00 00    	jne    0x140063d50
   140063c74:	83 7e 44 00          	cmp    DWORD PTR [rsi+0x44],0x0
   140063c78:	0f 85 d2 00 00 00    	jne    0x140063d50
   140063c7e:	4c 8b 6e 60          	mov    r13,QWORD PTR [rsi+0x60]
   140063c82:	4c 89 6c 24 60       	mov    QWORD PTR [rsp+0x60],r13
   140063c87:	44 8b 76 30          	mov    r14d,DWORD PTR [rsi+0x30]
   140063c8b:	44 89 74 24 40       	mov    DWORD PTR [rsp+0x40],r14d
   140063c90:	49 8b 45 f0          	mov    rax,QWORD PTR [r13-0x10]
   140063c94:	44 8b 40 30          	mov    r8d,DWORD PTR [rax+0x30]
   140063c98:	44 89 44 24 34       	mov    DWORD PTR [rsp+0x34],r8d
   140063c9d:	45 32 d2             	xor    r10b,r10b
   140063ca0:	41 b3 01             	mov    r11b,0x1
   140063ca3:	8b 56 4c             	mov    edx,DWORD PTR [rsi+0x4c]
   140063ca6:	45 32 c9             	xor    r9b,r9b
   140063ca9:	48 8b 4e 58          	mov    rcx,QWORD PTR [rsi+0x58]
   140063cad:	49 3b cd             	cmp    rcx,r13
   140063cb0:	0f 84 e7 00 00 00    	je     0x140063d9d
   140063cb6:	66 66 0f 1f 84 00 00 	data16 nop WORD PTR [rax+rax*1+0x0]
   140063cbd:	00 00 00 
   140063cc0:	48 8b 01             	mov    rax,QWORD PTR [rcx]
   140063cc3:	44 8b 40 28          	mov    r8d,DWORD PTR [rax+0x28]
   140063cc7:	41 83 f8 02          	cmp    r8d,0x2
   140063ccb:	74 0c                	je     0x140063cd9
   140063ccd:	41 83 f8 05          	cmp    r8d,0x5
   140063cd1:	75 39                	jne    0x140063d0c
   140063cd3:	83 78 30 02          	cmp    DWORD PTR [rax+0x30],0x2
   140063cd7:	75 33                	jne    0x140063d0c
   140063cd9:	45 0f b6 d3          	movzx  r10d,r11b
   140063cdd:	45 84 c9             	test   r9b,r9b
   140063ce0:	74 1a                	je     0x140063cfc
   140063ce2:	44 8b 40 4c          	mov    r8d,DWORD PTR [rax+0x4c]
   140063ce6:	41 8b c0             	mov    eax,r8d
   140063ce9:	2b c2                	sub    eax,edx
   140063ceb:	8b 7c 24 30          	mov    edi,DWORD PTR [rsp+0x30]
   140063cef:	3b c7                	cmp    eax,edi
   140063cf1:	0f 85 9e 00 00 00    	jne    0x140063d95
   140063cf7:	41 8b d0             	mov    edx,r8d
   140063cfa:	eb 10                	jmp    0x140063d0c
   140063cfc:	8b 78 4c             	mov    edi,DWORD PTR [rax+0x4c]
   140063cff:	2b fa                	sub    edi,edx
   140063d01:	89 7c 24 30          	mov    DWORD PTR [rsp+0x30],edi
   140063d05:	45 0f b6 cb          	movzx  r9d,r11b
   140063d09:	8b 50 4c             	mov    edx,DWORD PTR [rax+0x4c]
   140063d0c:	48 83 c1 10          	add    rcx,0x10
   140063d10:	49 3b cd             	cmp    rcx,r13
   140063d13:	75 ab                	jne    0x140063cc0
   140063d15:	8b 7c 24 30          	mov    edi,DWORD PTR [rsp+0x30]
   140063d19:	44 8b 44 24 34       	mov    r8d,DWORD PTR [rsp+0x34]
   140063d1e:	c7 46 30 00 00 00 00 	mov    DWORD PTR [rsi+0x30],0x0
   140063d25:	49 8b 45 f0          	mov    rax,QWORD PTR [r13-0x10]
   140063d29:	c7 40 30 00 00 00 00 	mov    DWORD PTR [rax+0x30],0x0
   140063d30:	41 83 fe 02          	cmp    r14d,0x2
   140063d34:	0f 84 66 02 00 00    	je     0x140063fa0
   140063d3a:	41 83 f8 02          	cmp    r8d,0x2
   140063d3e:	74 66                	je     0x140063da6
   140063d40:	45 84 d2             	test   r10b,r10b
   140063d43:	0f 85 79 03 00 00    	jne    0x1400640c2
   140063d49:	c7 46 44 00 00 00 00 	mov    DWORD PTR [rsi+0x44],0x0
   140063d50:	48 85 db             	test   rbx,rbx
   140063d53:	0f 84 97 01 00 00    	je     0x140063ef0
   140063d59:	b8 ff ff ff ff       	mov    eax,0xffffffff
   140063d5e:	f0 0f c1 43 08       	lock xadd DWORD PTR [rbx+0x8],eax
   140063d63:	83 f8 01             	cmp    eax,0x1
   140063d66:	0f 85 84 01 00 00    	jne    0x140063ef0
   140063d6c:	48 8b 03             	mov    rax,QWORD PTR [rbx]
   140063d6f:	48 8b cb             	mov    rcx,rbx
   140063d72:	ff 10                	call   QWORD PTR [rax]
   140063d74:	b8 ff ff ff ff       	mov    eax,0xffffffff
   140063d79:	f0 0f c1 43 0c       	lock xadd DWORD PTR [rbx+0xc],eax
   140063d7e:	83 f8 01             	cmp    eax,0x1
   140063d81:	0f 85 69 01 00 00    	jne    0x140063ef0
   140063d87:	48 8b 03             	mov    rax,QWORD PTR [rbx]
   140063d8a:	48 8b cb             	mov    rcx,rbx
   140063d8d:	ff 50 08             	call   QWORD PTR [rax+0x8]
   140063d90:	e9 5b 01 00 00       	jmp    0x140063ef0
   140063d95:	45 32 db             	xor    r11b,r11b
   140063d98:	e9 7c ff ff ff       	jmp    0x140063d19
   140063d9d:	8b 7c 24 30          	mov    edi,DWORD PTR [rsp+0x30]
   140063da1:	e9 78 ff ff ff       	jmp    0x140063d1e
   140063da6:	45 84 d2             	test   r10b,r10b
   140063da9:	0f 85 13 03 00 00    	jne    0x1400640c2
   140063daf:	c7 46 44 00 00 00 00 	mov    DWORD PTR [rsi+0x44],0x0
   140063db6:	4c 8b 7e 60          	mov    r15,QWORD PTR [rsi+0x60]
   140063dba:	48 8b 7e 58          	mov    rdi,QWORD PTR [rsi+0x58]
   140063dbe:	49 3b ff             	cmp    rdi,r15
   140063dc1:	0f 84 ce 00 00 00    	je     0x140063e95
   140063dc7:	48 8b 07             	mov    rax,QWORD PTR [rdi]
   140063dca:	83 78 28 02          	cmp    DWORD PTR [rax+0x28],0x2
   140063dce:	74 09                	je     0x140063dd9
   140063dd0:	48 83 c7 10          	add    rdi,0x10
   140063dd4:	49 3b ff             	cmp    rdi,r15
   140063dd7:	75 ee                	jne    0x140063dc7
   140063dd9:	49 3b ff             	cmp    rdi,r15
   140063ddc:	0f 84 b3 00 00 00    	je     0x140063e95
   140063de2:	4c 8d 77 10          	lea    r14,[rdi+0x10]
   140063de6:	4d 3b f7             	cmp    r14,r15
   140063de9:	74 72                	je     0x140063e5d
   140063deb:	0f 1f 44 00 00       	nop    DWORD PTR [rax+rax*1+0x0]
   140063df0:	49 8b 0e             	mov    rcx,QWORD PTR [r14]
   140063df3:	83 79 28 02          	cmp    DWORD PTR [rcx+0x28],0x2
   140063df7:	74 56                	je     0x140063e4f
   140063df9:	49 8b 46 08          	mov    rax,QWORD PTR [r14+0x8]
   140063dfd:	49 c7 06 00 00 00 00 	mov    QWORD PTR [r14],0x0
   140063e04:	49 c7 46 08 00 00 00 	mov    QWORD PTR [r14+0x8],0x0
   140063e0b:	00 
   140063e0c:	48 89 0f             	mov    QWORD PTR [rdi],rcx
   140063e0f:	48 8b 77 08          	mov    rsi,QWORD PTR [rdi+0x8]
   140063e13:	48 89 47 08          	mov    QWORD PTR [rdi+0x8],rax
   140063e17:	48 85 f6             	test   rsi,rsi
   140063e1a:	74 2f                	je     0x140063e4b
   140063e1c:	b8 ff ff ff ff       	mov    eax,0xffffffff
   140063e21:	f0 0f c1 46 08       	lock xadd DWORD PTR [rsi+0x8],eax
   140063e26:	83 f8 01             	cmp    eax,0x1
   140063e29:	75 20                	jne    0x140063e4b
   140063e2b:	48 8b 06             	mov    rax,QWORD PTR [rsi]
   140063e2e:	48 8b ce             	mov    rcx,rsi
   140063e31:	ff 10                	call   QWORD PTR [rax]
   140063e33:	b8 ff ff ff ff       	mov    eax,0xffffffff
   140063e38:	f0 0f c1 46 0c       	lock xadd DWORD PTR [rsi+0xc],eax
   140063e3d:	83 f8 01             	cmp    eax,0x1
   140063e40:	75 09                	jne    0x140063e4b
   140063e42:	48 8b 06             	mov    rax,QWORD PTR [rsi]
   140063e45:	48 8b ce             	mov    rcx,rsi
   140063e48:	ff 50 08             	call   QWORD PTR [rax+0x8]
   140063e4b:	48 83 c7 10          	add    rdi,0x10
   140063e4f:	49 83 c6 10          	add    r14,0x10
   140063e53:	4d 3b f7             	cmp    r14,r15
   140063e56:	75 98                	jne    0x140063df0
   140063e58:	48 8b 74 24 38       	mov    rsi,QWORD PTR [rsp+0x38]
   140063e5d:	49 3b ff             	cmp    rdi,r15
   140063e60:	74 33                	je     0x140063e95
   140063e62:	4c 8b c7             	mov    r8,rdi
   140063e65:	48 8b 56 60          	mov    rdx,QWORD PTR [rsi+0x60]
   140063e69:	49 8b cf             	mov    rcx,r15
   140063e6c:	e8 df 91 fe ff       	call   0x14004d050
   140063e71:	4c 8b f8             	mov    r15,rax
   140063e74:	4c 8b 76 60          	mov    r14,QWORD PTR [rsi+0x60]
   140063e78:	48 8b f8             	mov    rdi,rax
   140063e7b:	49 3b c6             	cmp    rax,r14
   140063e7e:	74 11                	je     0x140063e91
   140063e80:	48 8b cf             	mov    rcx,rdi
   140063e83:	e8 18 c8 fb ff       	call   0x1400206a0
   140063e88:	48 83 c7 10          	add    rdi,0x10
   140063e8c:	49 3b fe             	cmp    rdi,r14
   140063e8f:	75 ef                	jne    0x140063e80
   140063e91:	4c 89 7e 60          	mov    QWORD PTR [rsi+0x60],r15
   140063e95:	49 8b 45 f0          	mov    rax,QWORD PTR [r13-0x10]
   140063e99:	8b 48 4c             	mov    ecx,DWORD PTR [rax+0x4c]
   140063e9c:	89 4c 24 20          	mov    DWORD PTR [rsp+0x20],ecx
   140063ea0:	44 8b 48 40          	mov    r9d,DWORD PTR [rax+0x40]
   140063ea4:	44 8b 40 3c          	mov    r8d,DWORD PTR [rax+0x3c]
   140063ea8:	8b 50 38             	mov    edx,DWORD PTR [rax+0x38]
   140063eab:	48 8d 4c 24 50       	lea    rcx,[rsp+0x50]
   140063eb0:	e8 db 06 00 00       	call   0x140064590
   140063eb5:	90                   	nop
   140063eb6:	48 85 db             	test   rbx,rbx
   140063eb9:	74 2f                	je     0x140063eea
   140063ebb:	b8 ff ff ff ff       	mov    eax,0xffffffff
   140063ec0:	f0 0f c1 43 08       	lock xadd DWORD PTR [rbx+0x8],eax
   140063ec5:	83 f8 01             	cmp    eax,0x1
   140063ec8:	75 20                	jne    0x140063eea
   140063eca:	48 8b 03             	mov    rax,QWORD PTR [rbx]
   140063ecd:	48 8b cb             	mov    rcx,rbx
   140063ed0:	ff 10                	call   QWORD PTR [rax]
   140063ed2:	b8 ff ff ff ff       	mov    eax,0xffffffff
   140063ed7:	f0 0f c1 43 0c       	lock xadd DWORD PTR [rbx+0xc],eax
   140063edc:	83 f8 01             	cmp    eax,0x1
   140063edf:	75 09                	jne    0x140063eea
   140063ee1:	48 8b 03             	mov    rax,QWORD PTR [rbx]
   140063ee4:	48 8b cb             	mov    rcx,rbx
   140063ee7:	ff 50 08             	call   QWORD PTR [rax+0x8]
   140063eea:	41 bf ff ff ff 7f    	mov    r15d,0x7fffffff
   140063ef0:	49 83 c4 10          	add    r12,0x10
   140063ef4:	4c 89 64 24 70       	mov    QWORD PTR [rsp+0x70],r12
   140063ef9:	4c 3b 65 88          	cmp    r12,QWORD PTR [rbp-0x78]
   140063efd:	0f 85 2e fd ff ff    	jne    0x140063c31
   140063f03:	48 8b 4c 24 58       	mov    rcx,QWORD PTR [rsp+0x58]
   140063f08:	48 8b 75 c8          	mov    rsi,QWORD PTR [rbp-0x38]
   140063f0c:	48 8b 5d c0          	mov    rbx,QWORD PTR [rbp-0x40]
   140063f10:	48 3b de             	cmp    rbx,rsi
   140063f13:	0f 84 1f 06 00 00    	je     0x140064538
   140063f19:	0f 1f 80 00 00 00 00 	nop    DWORD PTR [rax+0x0]
   140063f20:	48 8b 39             	mov    rdi,QWORD PTR [rcx]
   140063f23:	48 8b 03             	mov    rax,QWORD PTR [rbx]
   140063f26:	48 c7 40 70 00 00 00 	mov    QWORD PTR [rax+0x70],0x0
   140063f2d:	00 
   140063f2e:	48 8b 48 78          	mov    rcx,QWORD PTR [rax+0x78]
   140063f32:	48 c7 40 78 00 00 00 	mov    QWORD PTR [rax+0x78],0x0
   140063f39:	00 
   140063f3a:	48 85 c9             	test   rcx,rcx
   140063f3d:	74 15                	je     0x140063f54
   140063f3f:	b8 ff ff ff ff       	mov    eax,0xffffffff
   140063f44:	f0 0f c1 41 0c       	lock xadd DWORD PTR [rcx+0xc],eax
   140063f49:	83 f8 01             	cmp    eax,0x1
   140063f4c:	75 06                	jne    0x140063f54
   140063f4e:	48 8b 01             	mov    rax,QWORD PTR [rcx]
   140063f51:	ff 50 08             	call   QWORD PTR [rax+0x8]
   140063f54:	48 8d 8f 28 03 00 00 	lea    rcx,[rdi+0x328]
   140063f5b:	48 8b 97 30 03 00 00 	mov    rdx,QWORD PTR [rdi+0x330]
   140063f62:	48 3b 97 38 03 00 00 	cmp    rdx,QWORD PTR [rdi+0x338]
   140063f69:	0f 84 af 05 00 00    	je     0x14006451e
   140063f6f:	33 c0                	xor    eax,eax
   140063f71:	48 89 02             	mov    QWORD PTR [rdx],rax
   140063f74:	48 89 42 08          	mov    QWORD PTR [rdx+0x8],rax
   140063f78:	48 8b 43 08          	mov    rax,QWORD PTR [rbx+0x8]
   140063f7c:	48 85 c0             	test   rax,rax
   140063f7f:	74 04                	je     0x140063f85
   140063f81:	f0 ff 40 08          	lock inc DWORD PTR [rax+0x8]
   140063f85:	48 8b 03             	mov    rax,QWORD PTR [rbx]
   140063f88:	48 89 02             	mov    QWORD PTR [rdx],rax
   140063f8b:	48 8b 43 08          	mov    rax,QWORD PTR [rbx+0x8]
   140063f8f:	48 89 42 08          	mov    QWORD PTR [rdx+0x8],rax
   140063f93:	48 83 87 30 03 00 00 	add    QWORD PTR [rdi+0x330],0x10
   140063f9a:	10 
   140063f9b:	e9 86 05 00 00       	jmp    0x140064526
   140063fa0:	41 83 f8 02          	cmp    r8d,0x2
   140063fa4:	74 12                	je     0x140063fb8
   140063fa6:	45 84 d2             	test   r10b,r10b
   140063fa9:	0f 85 13 01 00 00    	jne    0x1400640c2
   140063faf:	44 89 7e 44          	mov    DWORD PTR [rsi+0x44],r15d
   140063fb3:	e9 98 fd ff ff       	jmp    0x140063d50
   140063fb8:	45 84 d2             	test   r10b,r10b
   140063fbb:	0f 84 01 01 00 00    	je     0x1400640c2
   140063fc1:	45 84 db             	test   r11b,r11b
   140063fc4:	0f 84 f8 00 00 00    	je     0x1400640c2
   140063fca:	49 8b 45 f0          	mov    rax,QWORD PTR [r13-0x10]
   140063fce:	8b 48 4c             	mov    ecx,DWORD PTR [rax+0x4c]
   140063fd1:	2b 4e 4c             	sub    ecx,DWORD PTR [rsi+0x4c]
   140063fd4:	45 84 c9             	test   r9b,r9b
   140063fd7:	0f 45 cf             	cmovne ecx,edi
   140063fda:	89 4e 44             	mov    DWORD PTR [rsi+0x44],ecx
   140063fdd:	4c 8b 7e 60          	mov    r15,QWORD PTR [rsi+0x60]
   140063fe1:	48 8b 7e 58          	mov    rdi,QWORD PTR [rsi+0x58]
   140063fe5:	49 3b ff             	cmp    rdi,r15
   140063fe8:	0f 84 c8 fe ff ff    	je     0x140063eb6
   140063fee:	66 90                	xchg   ax,ax
   140063ff0:	48 8b 07             	mov    rax,QWORD PTR [rdi]
   140063ff3:	83 78 28 02          	cmp    DWORD PTR [rax+0x28],0x2
   140063ff7:	74 09                	je     0x140064002
   140063ff9:	48 83 c7 10          	add    rdi,0x10
   140063ffd:	49 3b ff             	cmp    rdi,r15
   140064000:	75 ee                	jne    0x140063ff0
   140064002:	49 3b ff             	cmp    rdi,r15
   140064005:	0f 84 ab fe ff ff    	je     0x140063eb6
   14006400b:	4c 8d 77 10          	lea    r14,[rdi+0x10]
   14006400f:	4d 3b f7             	cmp    r14,r15
   140064012:	74 6d                	je     0x140064081
   140064014:	49 8b 0e             	mov    rcx,QWORD PTR [r14]
   140064017:	83 79 28 02          	cmp    DWORD PTR [rcx+0x28],0x2
   14006401b:	74 56                	je     0x140064073
   14006401d:	49 8b 46 08          	mov    rax,QWORD PTR [r14+0x8]
   140064021:	49 c7 06 00 00 00 00 	mov    QWORD PTR [r14],0x0
   140064028:	49 c7 46 08 00 00 00 	mov    QWORD PTR [r14+0x8],0x0
   14006402f:	00 
   140064030:	48 89 0f             	mov    QWORD PTR [rdi],rcx
   140064033:	48 8b 77 08          	mov    rsi,QWORD PTR [rdi+0x8]
   140064037:	48 89 47 08          	mov    QWORD PTR [rdi+0x8],rax
   14006403b:	48 85 f6             	test   rsi,rsi
   14006403e:	74 2f                	je     0x14006406f
   140064040:	b8 ff ff ff ff       	mov    eax,0xffffffff
   140064045:	f0 0f c1 46 08       	lock xadd DWORD PTR [rsi+0x8],eax
   14006404a:	83 f8 01             	cmp    eax,0x1
   14006404d:	75 20                	jne    0x14006406f
   14006404f:	48 8b 06             	mov    rax,QWORD PTR [rsi]
   140064052:	48 8b ce             	mov    rcx,rsi
   140064055:	ff 10                	call   QWORD PTR [rax]
   140064057:	b8 ff ff ff ff       	mov    eax,0xffffffff
   14006405c:	f0 0f c1 46 0c       	lock xadd DWORD PTR [rsi+0xc],eax
   140064061:	83 f8 01             	cmp    eax,0x1
   140064064:	75 09                	jne    0x14006406f
   140064066:	48 8b 06             	mov    rax,QWORD PTR [rsi]
   140064069:	48 8b ce             	mov    rcx,rsi
   14006406c:	ff 50 08             	call   QWORD PTR [rax+0x8]
   14006406f:	48 83 c7 10          	add    rdi,0x10
   140064073:	49 83 c6 10          	add    r14,0x10
   140064077:	4d 3b f7             	cmp    r14,r15
   14006407a:	75 98                	jne    0x140064014
   14006407c:	48 8b 74 24 38       	mov    rsi,QWORD PTR [rsp+0x38]
   140064081:	49 3b ff             	cmp    rdi,r15
   140064084:	0f 84 2c fe ff ff    	je     0x140063eb6
   14006408a:	4c 8b c7             	mov    r8,rdi
   14006408d:	48 8b 56 60          	mov    rdx,QWORD PTR [rsi+0x60]
   140064091:	49 8b cf             	mov    rcx,r15
   140064094:	e8 b7 8f fe ff       	call   0x14004d050
   140064099:	4c 8b f8             	mov    r15,rax
   14006409c:	4c 8b 76 60          	mov    r14,QWORD PTR [rsi+0x60]
   1400640a0:	48 8b f8             	mov    rdi,rax
   1400640a3:	49 3b c6             	cmp    rax,r14
   1400640a6:	74 11                	je     0x1400640b9
   1400640a8:	48 8b cf             	mov    rcx,rdi
   1400640ab:	e8 f0 c5 fb ff       	call   0x1400206a0
   1400640b0:	48 83 c7 10          	add    rdi,0x10
   1400640b4:	49 3b fe             	cmp    rdi,r14
   1400640b7:	75 ef                	jne    0x1400640a8
   1400640b9:	4c 89 7e 60          	mov    QWORD PTR [rsi+0x60],r15
   1400640bd:	e9 f4 fd ff ff       	jmp    0x140063eb6
   1400640c2:	0f 57 c0             	xorps  xmm0,xmm0
   1400640c5:	33 c0                	xor    eax,eax
   1400640c7:	0f 57 c9             	xorps  xmm1,xmm1
   1400640ca:	f3 0f 7f 4d 90       	movdqu XMMWORD PTR [rbp-0x70],xmm1
   1400640cf:	48 89 45 a0          	mov    QWORD PTR [rbp-0x60],rax
   1400640d3:	0f 11 45 b0          	movups XMMWORD PTR [rbp-0x50],xmm0
   1400640d7:	48 85 db             	test   rbx,rbx
   1400640da:	74 04                	je     0x1400640e0
   1400640dc:	f0 ff 43 08          	lock inc DWORD PTR [rbx+0x8]
   1400640e0:	44 0f 28 45 e0       	movaps xmm8,XMMWORD PTR [rbp-0x20]
   1400640e5:	66 44 0f 7f 45 b0    	movdqa XMMWORD PTR [rbp-0x50],xmm8
   1400640eb:	48 8b 7e 58          	mov    rdi,QWORD PTR [rsi+0x58]
   1400640ef:	48 89 7c 24 48       	mov    QWORD PTR [rsp+0x48],rdi
   1400640f4:	4c 8b 76 60          	mov    r14,QWORD PTR [rsi+0x60]
   1400640f8:	4c 89 74 24 78       	mov    QWORD PTR [rsp+0x78],r14
   1400640fd:	49 3b fe             	cmp    rdi,r14
   140064100:	0f 84 92 02 00 00    	je     0x140064398
   140064106:	4c 8b 65 98          	mov    r12,QWORD PTR [rbp-0x68]
   14006410a:	66 0f 1f 44 00 00    	nop    WORD PTR [rax+rax*1+0x0]
   140064110:	48 8b 07             	mov    rax,QWORD PTR [rdi]
   140064113:	83 78 28 02          	cmp    DWORD PTR [rax+0x28],0x2
   140064117:	75 59                	jne    0x140064172
   140064119:	4c 3b 65 a0          	cmp    r12,QWORD PTR [rbp-0x60]
   14006411d:	74 3f                	je     0x14006415e
   14006411f:	49 c7 04 24 00 00 00 	mov    QWORD PTR [r12],0x0
   140064126:	00 
   140064127:	49 c7 44 24 08 00 00 	mov    QWORD PTR [r12+0x8],0x0
   14006412e:	00 00 
   140064130:	48 8b 47 08          	mov    rax,QWORD PTR [rdi+0x8]
   140064134:	48 85 c0             	test   rax,rax
   140064137:	74 04                	je     0x14006413d
   140064139:	f0 ff 40 08          	lock inc DWORD PTR [rax+0x8]
   14006413d:	48 8b 07             	mov    rax,QWORD PTR [rdi]
   140064140:	49 89 04 24          	mov    QWORD PTR [r12],rax
   140064144:	48 8b 47 08          	mov    rax,QWORD PTR [rdi+0x8]
   140064148:	49 89 44 24 08       	mov    QWORD PTR [r12+0x8],rax
   14006414d:	4c 8b 65 98          	mov    r12,QWORD PTR [rbp-0x68]
   140064151:	49 83 c4 10          	add    r12,0x10
   140064155:	4c 89 65 98          	mov    QWORD PTR [rbp-0x68],r12
   140064159:	e9 0a 02 00 00       	jmp    0x140064368
   14006415e:	4c 8b c7             	mov    r8,rdi
   140064161:	49 8b d4             	mov    rdx,r12
   140064164:	48 8d 4d 90          	lea    rcx,[rbp-0x70]
   140064168:	e8 33 c6 fb ff       	call   0x1400207a0
   14006416d:	e9 f2 01 00 00       	jmp    0x140064364
   140064172:	4c 8b 6d 90          	mov    r13,QWORD PTR [rbp-0x70]
   140064176:	4d 3b ec             	cmp    r13,r12
   140064179:	0f 84 64 01 00 00    	je     0x1400642e3
   14006417f:	90                   	nop
   140064180:	0f 57 c0             	xorps  xmm0,xmm0
   140064183:	0f 11 45 f0          	movups XMMWORD PTR [rbp-0x10],xmm0
   140064187:	49 8b 45 08          	mov    rax,QWORD PTR [r13+0x8]
   14006418b:	48 85 c0             	test   rax,rax
   14006418e:	74 04                	je     0x140064194
   140064190:	f0 ff 40 08          	lock inc DWORD PTR [rax+0x8]
   140064194:	49 8b 45 00          	mov    rax,QWORD PTR [r13+0x0]
   140064198:	48 89 45 f0          	mov    QWORD PTR [rbp-0x10],rax
   14006419c:	4d 8b 7d 08          	mov    r15,QWORD PTR [r13+0x8]
   1400641a0:	4c 89 7d f8          	mov    QWORD PTR [rbp-0x8],r15
   1400641a4:	44 8b 70 4c          	mov    r14d,DWORD PTR [rax+0x4c]
   1400641a8:	0f 57 d2             	xorps  xmm2,xmm2
   1400641ab:	f3 41 0f 2a d6       	cvtsi2ss xmm2,r14d
   1400641b0:	48 8b 37             	mov    rsi,QWORD PTR [rdi]
   1400641b3:	0f 57 db             	xorps  xmm3,xmm3
   1400641b6:	f3 0f 2a 5e 4c       	cvtsi2ss xmm3,DWORD PTR [rsi+0x4c]
   1400641bb:	48 8b 5d b0          	mov    rbx,QWORD PTR [rbp-0x50]
   1400641bf:	0f 57 c0             	xorps  xmm0,xmm0
   1400641c2:	f3 0f 2a 43 4c       	cvtsi2ss xmm0,DWORD PTR [rbx+0x4c]
   1400641c7:	0f 5a c8             	cvtps2pd xmm1,xmm0
   1400641ca:	0f 5a e2             	cvtps2pd xmm4,xmm2
   1400641cd:	f2 0f 5c e1          	subsd  xmm4,xmm1
   1400641d1:	0f 5a c3             	cvtps2pd xmm0,xmm3
   1400641d4:	f2 0f 5c c1          	subsd  xmm0,xmm1
   1400641d8:	f2 0f 5e e0          	divsd  xmm4,xmm0
   1400641dc:	66 0f 5a cc          	cvtpd2ps xmm1,xmm4
   1400641e0:	0f 57 d2             	xorps  xmm2,xmm2
   1400641e3:	f3 0f 2a 56 38       	cvtsi2ss xmm2,DWORD PTR [rsi+0x38]
   1400641e8:	0f 57 c0             	xorps  xmm0,xmm0
   1400641eb:	f3 0f 2a 43 38       	cvtsi2ss xmm0,DWORD PTR [rbx+0x38]
   1400641f0:	0f 5a f9             	cvtps2pd xmm7,xmm1
   1400641f3:	41 0f 28 f1          	movaps xmm6,xmm9
   1400641f7:	f2 0f 5c f7          	subsd  xmm6,xmm7
   1400641fb:	0f 5a c8             	cvtps2pd xmm1,xmm0
   1400641fe:	f2 0f 59 ce          	mulsd  xmm1,xmm6
   140064202:	0f 5a c2             	cvtps2pd xmm0,xmm2
   140064205:	f2 0f 59 c7          	mulsd  xmm0,xmm7
   140064209:	f2 0f 58 c8          	addsd  xmm1,xmm0
   14006420d:	66 0f 5a c1          	cvtpd2ps xmm0,xmm1
   140064211:	e8 ca b0 26 00       	call   0x1402cf2e0
   140064216:	f3 0f 2c f8          	cvttss2si edi,xmm0
   14006421a:	0f 57 d2             	xorps  xmm2,xmm2
   14006421d:	f3 0f 2a 56 3c       	cvtsi2ss xmm2,DWORD PTR [rsi+0x3c]
   140064222:	0f 57 c9             	xorps  xmm1,xmm1
   140064225:	f3 0f 2a 4b 3c       	cvtsi2ss xmm1,DWORD PTR [rbx+0x3c]
   14006422a:	0f 5a d9             	cvtps2pd xmm3,xmm1
   14006422d:	f2 0f 59 de          	mulsd  xmm3,xmm6
   140064231:	0f 5a c2             	cvtps2pd xmm0,xmm2
   140064234:	f2 0f 59 c7          	mulsd  xmm0,xmm7
   140064238:	f2 0f 58 d8          	addsd  xmm3,xmm0
   14006423c:	66 0f 5a c3          	cvtpd2ps xmm0,xmm3
   140064240:	e8 0b ab 26 00       	call   0x1402ced50
   140064245:	f3 0f 2c d8          	cvttss2si ebx,xmm0
   140064249:	0f 57 d2             	xorps  xmm2,xmm2
   14006424c:	f3 0f 2a 56 40       	cvtsi2ss xmm2,DWORD PTR [rsi+0x40]
   140064251:	48 8b 45 b0          	mov    rax,QWORD PTR [rbp-0x50]
   140064255:	0f 57 c9             	xorps  xmm1,xmm1
   140064258:	f3 0f 2a 48 40       	cvtsi2ss xmm1,DWORD PTR [rax+0x40]
   14006425d:	0f 5a d9             	cvtps2pd xmm3,xmm1
   140064260:	f2 0f 59 de          	mulsd  xmm3,xmm6
   140064264:	0f 5a c2             	cvtps2pd xmm0,xmm2
   140064267:	f2 0f 59 c7          	mulsd  xmm0,xmm7
   14006426b:	f2 0f 58 d8          	addsd  xmm3,xmm0
   14006426f:	66 0f 5a c3          	cvtpd2ps xmm0,xmm3
   140064273:	e8 0c 96 24 00       	call   0x1402ad884
   140064278:	f3 44 0f 2c c8       	cvttss2si r9d,xmm0
   14006427d:	44 89 74 24 20       	mov    DWORD PTR [rsp+0x20],r14d
   140064282:	44 8b c3             	mov    r8d,ebx
   140064285:	8b d7                	mov    edx,edi
   140064287:	48 8d 4c 24 50       	lea    rcx,[rsp+0x50]
   14006428c:	e8 ff 02 00 00       	call   0x140064590
   140064291:	90                   	nop
   140064292:	4d 85 ff             	test   r15,r15
   140064295:	74 31                	je     0x1400642c8
   140064297:	b8 ff ff ff ff       	mov    eax,0xffffffff
   14006429c:	f0 41 0f c1 47 08    	lock xadd DWORD PTR [r15+0x8],eax
   1400642a2:	83 f8 01             	cmp    eax,0x1
   1400642a5:	75 21                	jne    0x1400642c8
   1400642a7:	49 8b 07             	mov    rax,QWORD PTR [r15]
   1400642aa:	49 8b cf             	mov    rcx,r15
   1400642ad:	ff 10                	call   QWORD PTR [rax]
   1400642af:	b8 ff ff ff ff       	mov    eax,0xffffffff
   1400642b4:	f0 41 0f c1 47 0c    	lock xadd DWORD PTR [r15+0xc],eax
   1400642ba:	83 f8 01             	cmp    eax,0x1
   1400642bd:	75 09                	jne    0x1400642c8
   1400642bf:	49 8b 07             	mov    rax,QWORD PTR [r15]
   1400642c2:	49 8b cf             	mov    rcx,r15
   1400642c5:	ff 50 08             	call   QWORD PTR [rax+0x8]
   1400642c8:	49 83 c5 10          	add    r13,0x10
   1400642cc:	4d 3b ec             	cmp    r13,r12
   1400642cf:	48 8b 7c 24 48       	mov    rdi,QWORD PTR [rsp+0x48]
   1400642d4:	0f 85 a6 fe ff ff    	jne    0x140064180
   1400642da:	4c 8b 65 98          	mov    r12,QWORD PTR [rbp-0x68]
   1400642de:	4c 8b 74 24 78       	mov    r14,QWORD PTR [rsp+0x78]
   1400642e3:	48 8b 5d 90          	mov    rbx,QWORD PTR [rbp-0x70]
   1400642e7:	49 3b dc             	cmp    rbx,r12
   1400642ea:	74 1d                	je     0x140064309
   1400642ec:	0f 1f 40 00          	nop    DWORD PTR [rax+0x0]
   1400642f0:	48 8b cb             	mov    rcx,rbx
   1400642f3:	e8 a8 c3 fb ff       	call   0x1400206a0
   1400642f8:	48 83 c3 10          	add    rbx,0x10
   1400642fc:	49 3b dc             	cmp    rbx,r12
   1400642ff:	75 ef                	jne    0x1400642f0
   140064301:	4c 8b 65 90          	mov    r12,QWORD PTR [rbp-0x70]
   140064305:	4c 89 65 98          	mov    QWORD PTR [rbp-0x68],r12
   140064309:	48 8b 47 08          	mov    rax,QWORD PTR [rdi+0x8]
   14006430d:	48 85 c0             	test   rax,rax
   140064310:	74 08                	je     0x14006431a
   140064312:	f0 ff 40 08          	lock inc DWORD PTR [rax+0x8]
   140064316:	4c 8b 65 98          	mov    r12,QWORD PTR [rbp-0x68]
   14006431a:	48 8b 07             	mov    rax,QWORD PTR [rdi]
   14006431d:	48 89 45 b0          	mov    QWORD PTR [rbp-0x50],rax
   140064321:	48 8b 75 b8          	mov    rsi,QWORD PTR [rbp-0x48]
   140064325:	48 8b de             	mov    rbx,rsi
   140064328:	48 8b 47 08          	mov    rax,QWORD PTR [rdi+0x8]
   14006432c:	48 89 45 b8          	mov    QWORD PTR [rbp-0x48],rax
   140064330:	48 85 f6             	test   rsi,rsi
   140064333:	74 33                	je     0x140064368
   140064335:	b8 ff ff ff ff       	mov    eax,0xffffffff
   14006433a:	f0 0f c1 46 08       	lock xadd DWORD PTR [rsi+0x8],eax
   14006433f:	83 f8 01             	cmp    eax,0x1
   140064342:	75 20                	jne    0x140064364
   140064344:	48 8b 06             	mov    rax,QWORD PTR [rsi]
   140064347:	48 8b cb             	mov    rcx,rbx
   14006434a:	ff 10                	call   QWORD PTR [rax]
   14006434c:	b8 ff ff ff ff       	mov    eax,0xffffffff
   140064351:	f0 0f c1 46 0c       	lock xadd DWORD PTR [rsi+0xc],eax
   140064356:	83 f8 01             	cmp    eax,0x1
   140064359:	75 09                	jne    0x140064364
   14006435b:	48 8b 06             	mov    rax,QWORD PTR [rsi]
   14006435e:	48 8b cb             	mov    rcx,rbx
   140064361:	ff 50 08             	call   QWORD PTR [rax+0x8]
   140064364:	4c 8b 65 98          	mov    r12,QWORD PTR [rbp-0x68]
   140064368:	48 83 c7 10          	add    rdi,0x10
   14006436c:	48 89 7c 24 48       	mov    QWORD PTR [rsp+0x48],rdi
   140064371:	49 3b fe             	cmp    rdi,r14
   140064374:	0f 85 96 fd ff ff    	jne    0x140064110
   14006437a:	48 8b 5d 80          	mov    rbx,QWORD PTR [rbp-0x80]
   14006437e:	48 8b 74 24 38       	mov    rsi,QWORD PTR [rsp+0x38]
   140064383:	4c 8b 6c 24 60       	mov    r13,QWORD PTR [rsp+0x60]
   140064388:	44 8b 44 24 34       	mov    r8d,DWORD PTR [rsp+0x34]
   14006438d:	4c 8b 64 24 70       	mov    r12,QWORD PTR [rsp+0x70]
   140064392:	41 bf ff ff ff 7f    	mov    r15d,0x7fffffff
   140064398:	33 c0                	xor    eax,eax
   14006439a:	83 7c 24 40 02       	cmp    DWORD PTR [rsp+0x40],0x2
   14006439f:	41 0f 44 c7          	cmove  eax,r15d
   1400643a3:	89 46 44             	mov    DWORD PTR [rsi+0x44],eax
   1400643a6:	41 83 f8 02          	cmp    r8d,0x2
   1400643aa:	75 20                	jne    0x1400643cc
   1400643ac:	49 8b 45 f0          	mov    rax,QWORD PTR [r13-0x10]
   1400643b0:	8b 48 4c             	mov    ecx,DWORD PTR [rax+0x4c]
   1400643b3:	89 4c 24 20          	mov    DWORD PTR [rsp+0x20],ecx
   1400643b7:	44 8b 48 40          	mov    r9d,DWORD PTR [rax+0x40]
   1400643bb:	44 8b 40 3c          	mov    r8d,DWORD PTR [rax+0x3c]
   1400643bf:	8b 50 38             	mov    edx,DWORD PTR [rax+0x38]
   1400643c2:	48 8d 4c 24 50       	lea    rcx,[rsp+0x50]
   1400643c7:	e8 c4 01 00 00       	call   0x140064590
   1400643cc:	4c 8b 7e 60          	mov    r15,QWORD PTR [rsi+0x60]
   1400643d0:	48 8b 7e 58          	mov    rdi,QWORD PTR [rsi+0x58]
   1400643d4:	49 3b ff             	cmp    rdi,r15
   1400643d7:	0f 84 cc 00 00 00    	je     0x1400644a9
   1400643dd:	0f 1f 00             	nop    DWORD PTR [rax]
   1400643e0:	48 8b 07             	mov    rax,QWORD PTR [rdi]
   1400643e3:	83 78 28 02          	cmp    DWORD PTR [rax+0x28],0x2
   1400643e7:	74 09                	je     0x1400643f2
   1400643e9:	48 83 c7 10          	add    rdi,0x10
   1400643ed:	49 3b ff             	cmp    rdi,r15
   1400643f0:	75 ee                	jne    0x1400643e0
   1400643f2:	49 3b ff             	cmp    rdi,r15
   1400643f5:	0f 84 ae 00 00 00    	je     0x1400644a9
   1400643fb:	4c 8d 77 10          	lea    r14,[rdi+0x10]
   1400643ff:	4d 3b f7             	cmp    r14,r15
   140064402:	74 6d                	je     0x140064471
   140064404:	49 8b 0e             	mov    rcx,QWORD PTR [r14]
   140064407:	83 79 28 02          	cmp    DWORD PTR [rcx+0x28],0x2
   14006440b:	74 56                	je     0x140064463
   14006440d:	49 8b 46 08          	mov    rax,QWORD PTR [r14+0x8]
   140064411:	49 c7 06 00 00 00 00 	mov    QWORD PTR [r14],0x0
   140064418:	49 c7 46 08 00 00 00 	mov    QWORD PTR [r14+0x8],0x0
   14006441f:	00 
   140064420:	48 89 0f             	mov    QWORD PTR [rdi],rcx
   140064423:	48 8b 77 08          	mov    rsi,QWORD PTR [rdi+0x8]
   140064427:	48 89 47 08          	mov    QWORD PTR [rdi+0x8],rax
   14006442b:	48 85 f6             	test   rsi,rsi
   14006442e:	74 2f                	je     0x14006445f
   140064430:	b8 ff ff ff ff       	mov    eax,0xffffffff
   140064435:	f0 0f c1 46 08       	lock xadd DWORD PTR [rsi+0x8],eax
   14006443a:	83 f8 01             	cmp    eax,0x1
   14006443d:	75 20                	jne    0x14006445f
   14006443f:	48 8b 06             	mov    rax,QWORD PTR [rsi]
   140064442:	48 8b ce             	mov    rcx,rsi
   140064445:	ff 10                	call   QWORD PTR [rax]
   140064447:	b8 ff ff ff ff       	mov    eax,0xffffffff
   14006444c:	f0 0f c1 46 0c       	lock xadd DWORD PTR [rsi+0xc],eax
   140064451:	83 f8 01             	cmp    eax,0x1
   140064454:	75 09                	jne    0x14006445f
   140064456:	48 8b 06             	mov    rax,QWORD PTR [rsi]
   140064459:	48 8b ce             	mov    rcx,rsi
   14006445c:	ff 50 08             	call   QWORD PTR [rax+0x8]
   14006445f:	48 83 c7 10          	add    rdi,0x10
   140064463:	49 83 c6 10          	add    r14,0x10
   140064467:	4d 3b f7             	cmp    r14,r15
   14006446a:	75 98                	jne    0x140064404
   14006446c:	48 8b 74 24 38       	mov    rsi,QWORD PTR [rsp+0x38]
   140064471:	49 3b ff             	cmp    rdi,r15
   140064474:	74 33                	je     0x1400644a9
   140064476:	4c 8b c7             	mov    r8,rdi
   140064479:	48 8b 56 60          	mov    rdx,QWORD PTR [rsi+0x60]
   14006447d:	49 8b cf             	mov    rcx,r15
   140064480:	e8 cb 8b fe ff       	call   0x14004d050
   140064485:	4c 8b f8             	mov    r15,rax
   140064488:	4c 8b 76 60          	mov    r14,QWORD PTR [rsi+0x60]
   14006448c:	48 8b f8             	mov    rdi,rax
   14006448f:	49 3b c6             	cmp    rax,r14
   140064492:	74 11                	je     0x1400644a5
   140064494:	48 8b cf             	mov    rcx,rdi
   140064497:	e8 04 c2 fb ff       	call   0x1400206a0
   14006449c:	48 83 c7 10          	add    rdi,0x10
   1400644a0:	49 3b fe             	cmp    rdi,r14
   1400644a3:	75 ef                	jne    0x140064494
   1400644a5:	4c 89 7e 60          	mov    QWORD PTR [rsi+0x60],r15
   1400644a9:	0f 57 c0             	xorps  xmm0,xmm0
   1400644ac:	66 0f 7f 44 24 60    	movdqa XMMWORD PTR [rsp+0x60],xmm0
   1400644b2:	48 85 db             	test   rbx,rbx
   1400644b5:	74 04                	je     0x1400644bb
   1400644b7:	f0 ff 43 08          	lock inc DWORD PTR [rbx+0x8]
   1400644bb:	66 44 0f 7f 44 24 60 	movdqa XMMWORD PTR [rsp+0x60],xmm8
   1400644c2:	4c 8d 44 24 60       	lea    r8,[rsp+0x60]
   1400644c7:	ba 15 00 00 00       	mov    edx,0x15
   1400644cc:	48 8b 4c 24 58       	mov    rcx,QWORD PTR [rsp+0x58]
   1400644d1:	e8 ca f5 ff ff       	call   0x140063aa0
   1400644d6:	90                   	nop
   1400644d7:	48 8b 75 b8          	mov    rsi,QWORD PTR [rbp-0x48]
   1400644db:	48 85 f6             	test   rsi,rsi
   1400644de:	74 30                	je     0x140064510
   1400644e0:	b8 ff ff ff ff       	mov    eax,0xffffffff
   1400644e5:	f0 0f c1 46 08       	lock xadd DWORD PTR [rsi+0x8],eax
   1400644ea:	83 f8 01             	cmp    eax,0x1
   1400644ed:	75 21                	jne    0x140064510
   1400644ef:	48 8b 06             	mov    rax,QWORD PTR [rsi]
   1400644f2:	48 8b ce             	mov    rcx,rsi
   1400644f5:	ff 10                	call   QWORD PTR [rax]
   1400644f7:	b8 ff ff ff ff       	mov    eax,0xffffffff
   1400644fc:	f0 0f c1 46 0c       	lock xadd DWORD PTR [rsi+0xc],eax
   140064501:	83 f8 01             	cmp    eax,0x1
   140064504:	75 0a                	jne    0x140064510
   140064506:	48 8b 06             	mov    rax,QWORD PTR [rsi]
   140064509:	48 8b ce             	mov    rcx,rsi
   14006450c:	ff 50 08             	call   QWORD PTR [rax+0x8]
   14006450f:	90                   	nop
   140064510:	48 8d 4d 90          	lea    rcx,[rbp-0x70]
   140064514:	e8 b7 bc fb ff       	call   0x1400201d0
   140064519:	e9 98 f9 ff ff       	jmp    0x140063eb6
   14006451e:	4c 8b c3             	mov    r8,rbx
   140064521:	e8 7a c2 fb ff       	call   0x1400207a0
   140064526:	48 83 c3 10          	add    rbx,0x10
   14006452a:	48 3b de             	cmp    rbx,rsi
   14006452d:	48 8b 4c 24 58       	mov    rcx,QWORD PTR [rsp+0x58]
   140064532:	0f 85 e8 f9 ff ff    	jne    0x140063f20
   140064538:	48 8d 4d c0          	lea    rcx,[rbp-0x40]
   14006453c:	e8 8f bc fb ff       	call   0x1400201d0
   140064541:	b0 01                	mov    al,0x1
   140064543:	48 8b 4d 00          	mov    rcx,QWORD PTR [rbp+0x0]
   140064547:	48 33 cc             	xor    rcx,rsp
   14006454a:	e8 61 81 23 00       	call   0x14029c6b0
   14006454f:	4c 8d 9c 24 50 01 00 	lea    r11,[rsp+0x150]
   140064556:	00 
   140064557:	49 8b 5b 38          	mov    rbx,QWORD PTR [r11+0x38]
   14006455b:	49 8b 73 40          	mov    rsi,QWORD PTR [r11+0x40]
   14006455f:	49 8b 7b 48          	mov    rdi,QWORD PTR [r11+0x48]
   140064563:	41 0f 28 73 f0       	movaps xmm6,XMMWORD PTR [r11-0x10]
   140064568:	41 0f 28 7b e0       	movaps xmm7,XMMWORD PTR [r11-0x20]
   14006456d:	45 0f 28 43 d0       	movaps xmm8,XMMWORD PTR [r11-0x30]
   140064572:	45 0f 28 4b c0       	movaps xmm9,XMMWORD PTR [r11-0x40]
   140064577:	49 8b e3             	mov    rsp,r11
   14006457a:	41 5f                	pop    r15
   14006457c:	41 5e                	pop    r14
   14006457e:	41 5d                	pop    r13
   140064580:	41 5c                	pop    r12
   140064582:	5d                   	pop    rbp
   140064583:	c3                   	ret
   140064584:	cc                   	int3
   140064585:	cc                   	int3
   140064586:	cc                   	int3
   140064587:	cc                   	int3
   140064588:	cc                   	int3
   140064589:	cc                   	int3
   14006458a:	cc                   	int3
   14006458b:	cc                   	int3
   14006458c:	cc                   	int3
   14006458d:	cc                   	int3
   14006458e:	cc                   	int3
   14006458f:	cc                   	int3
