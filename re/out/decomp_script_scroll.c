=== FUN_140094c40 140094c40

void FUN_140094c40(longlong param_1,undefined4 param_2,undefined4 param_3,longlong param_4)

{
  char cVar1;
  longlong *plVar2;
  longlong *plVar3;
  byte bVar4;
  HWND pHVar5;
  CWnd *pCVar6;
  longlong *plVar7;
  byte bVar8;
  
  if ((param_4 != 0) && (*(longlong *)(param_4 + 0x40) != 0)) {
    bVar8 = 0;
    plVar7 = (longlong *)**(longlong **)(param_1 + 0xf0);
    if (*(char *)((longlong)plVar7 + 0x19) == '\0') {
      do {
        bVar4 = (**(code **)(*(longlong *)plVar7[8] + 8))
                          ((longlong *)plVar7[8],0x114,*(undefined8 *)(param_4 + 0x40));
        bVar8 = bVar8 | bVar4;
        plVar2 = (longlong *)plVar7[2];
        if (*(char *)((longlong)plVar2 + 0x19) == '\0') {
          cVar1 = *(char *)(*plVar2 + 0x19);
          plVar7 = plVar2;
          plVar2 = (longlong *)*plVar2;
          while (cVar1 == '\0') {
            cVar1 = *(char *)(*plVar2 + 0x19);
            plVar7 = plVar2;
            plVar2 = (longlong *)*plVar2;
          }
        }
        else {
          cVar1 = *(char *)(plVar7[1] + 0x19);
          plVar3 = (longlong *)plVar7[1];
          plVar2 = plVar7;
          while ((plVar7 = plVar3, cVar1 == '\0' && (plVar2 == (longlong *)plVar7[2]))) {
            cVar1 = *(char *)(plVar7[1] + 0x19);
            plVar3 = (longlong *)plVar7[1];
            plVar2 = plVar7;
          }
        }
      } while (*(char *)((longlong)plVar7 + 0x19) == '\0');
      if (bVar8 != 0) {
        pHVar5 = GetParent(*(HWND *)(param_1 + 0x40));
        pCVar6 = CWnd::FromHandle(pHVar5);
        PostMessageW(*(HWND *)(pCVar6 + 0x40),0x111,0,*(LPARAM *)(param_1 + 0x40));
      }
    }
  }
  FUN_1400f73a0(param_1,param_2,param_3,param_4);
  return;
}


=== FUN_140094d60 140094d60

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_140094d60(longlong param_1,undefined4 param_2,undefined4 param_3,longlong param_4)

{
  uint uVar1;
  int iVar2;
  int iVar3;
  int iVar4;
  float fVar5;
  undefined1 auStack_b8 [32];
  undefined8 local_98;
  undefined8 local_90;
  RECT *local_88;
  undefined4 local_80;
  undefined4 local_78;
  undefined4 local_74;
  undefined8 local_70;
  undefined8 uStack_68;
  int local_60;
  RECT local_58;
  ulonglong local_48;
  
  local_48 = DAT_1403f19c0 ^ (ulonglong)auStack_b8;
  if (param_4 == 0) {
    if (*(char *)(param_1 + 0x104) == '\0') {
      return;
    }
    local_60 = 0;
    local_78 = 0x1c;
    local_70 = 0;
    uStack_68 = 0;
    local_74 = 0x17;
    FUN_1400f609c(param_1,1,&local_78,0x17);
    uVar1 = GetDpiForWindow(*(undefined8 *)(param_1 + 0x40));
    iVar4 = uStack_68._4_4_;
    switch(param_2) {
    case 0:
      fVar5 = (float)uStack_68._4_4_ - (float)((double)uVar1 / _DAT_140398700) * DAT_140398788;
      if (fVar5 <= (float)(int)local_70) {
        fVar5 = (float)(int)local_70;
      }
      iVar4 = (int)fVar5;
      break;
    case 1:
      fVar5 = (float)((double)uVar1 / _DAT_140398700) * DAT_140398788 + (float)uStack_68._4_4_;
      if ((float)local_70._4_4_ <= fVar5) {
        fVar5 = (float)local_70._4_4_;
      }
      iVar4 = (int)fVar5;
      break;
    case 2:
      iVar4 = (int)local_70;
      if ((int)local_70 < uStack_68._4_4_ - (int)uStack_68) {
        iVar4 = uStack_68._4_4_ - (int)uStack_68;
      }
      break;
    case 3:
      iVar4 = local_70._4_4_;
      if (uStack_68._4_4_ + (int)uStack_68 < local_70._4_4_) {
        iVar4 = uStack_68._4_4_ + (int)uStack_68;
      }
      break;
    case 4:
    case 5:
      iVar4 = local_60;
      break;
    case 6:
      iVar4 = (int)local_70;
      break;
    case 7:
      iVar4 = local_70._4_4_;
    }
    iVar3 = local_70._4_4_ - (int)uStack_68;
    iVar2 = iVar4;
    if (iVar3 <= iVar4) {
      iVar2 = iVar3;
    }
    if (iVar2 < 0) {
      iVar3 = 0;
    }
    else if (iVar4 < iVar3) {
      iVar3 = iVar4;
    }
    iVar3 = *(int *)(param_1 + 0x100) - iVar3;
    if (iVar3 != 0) {
      local_80 = 1;
      local_88 = &local_58;
      local_90 = 0;
      local_98 = 0;
      local_58.left = 0;
      local_58.top = 0;
      local_58.right = 0;
      local_58.bottom = 0;
      FUN_1400fec2c(param_1,0,iVar3,0);
      FUN_1400f9808(param_1,1,iVar4);
      InvalidateRect(*(HWND *)(param_1 + 0x40),&local_58,1);
      *(int *)(param_1 + 0x100) = *(int *)(param_1 + 0x100) - iVar3;
    }
  }
  FUN_1400f73a0(param_1,param_2,param_3,param_4);
  return;
}


=== FUN_140094f90 140094f90

undefined8 FUN_140094f90(longlong param_1,ulonglong param_2,short param_3)

{
  undefined8 uVar1;
  
  if ((param_2 & 0xc) != 0) {
    uVar1 = FUN_1400f5620();
    return uVar1;
  }
  if (*(char *)(param_1 + 0x104) != '\0') {
    FUN_140094d60(param_1,param_3 < 1,0,0);
  }
  return 1;
}


=== 1400b7a50 <no function>
=== FUN_14003fa60 14003fa60

void FUN_14003fa60(longlong *param_1,undefined4 param_2,undefined4 param_3,longlong param_4)

{
  longlong lVar1;
  
  if (param_4 != 0) {
    lVar1 = 0;
    if (param_1 != (longlong *)0xfffffffffffffd60) {
      lVar1 = param_1[0x5c];
    }
    if (*(longlong *)(param_4 + 0x40) == lVar1) {
      (**(code **)(*param_1 + 0x318))();
    }
  }
  FUN_1400f73a0(param_1,param_2,param_3,param_4);
  return;
}


