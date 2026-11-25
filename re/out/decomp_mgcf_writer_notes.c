=== FUN_140056750 140056750

void FUN_140056750(longlong param_1,int param_2,longlong *param_3)

{
  undefined8 *puVar1;
  int iVar2;
  longlong *plVar3;
  longlong lVar4;
  double dVar5;
  undefined8 *puVar6;
  undefined8 uVar7;
  undefined2 *puVar8;
  longlong *plVar9;
  undefined1 local_48 [48];
  
  dVar5 = DAT_1403986d0;
  if (param_3 == (longlong *)0x0) {
    param_3 = (longlong *)(*(longlong *)(param_1 + 8) + 0x328);
  }
  plVar9 = (longlong *)*param_3;
  plVar3 = (longlong *)param_3[1];
  if (plVar9 != plVar3) {
    do {
      lVar4 = *(longlong *)(param_1 + 0x18);
      puVar6 = (undefined8 *)FUN_140003e70(local_48,param_2,0x2e);
      puVar1 = puVar6 + 2;
      if (7 < (ulonglong)puVar6[3]) {
        puVar6 = (undefined8 *)*puVar6;
      }
      FUN_140059b10(lVar4 + 0x10,puVar6,*puVar1);
      FUN_140002a40(local_48);
      switch(*(undefined4 *)(*plVar9 + 0x24)) {
      case 1:
        puVar8 = &DAT_140351398;
        break;
      case 2:
        puVar8 = &DAT_14035139c;
        break;
      case 3:
        puVar8 = &DAT_1403513a0;
        break;
      case 4:
        puVar8 = &DAT_1403513a4;
        break;
      case 5:
        puVar8 = &DAT_1403513a8;
        break;
      case 6:
        puVar8 = &DAT_1403513ac;
        break;
      case 7:
        puVar8 = &DAT_1403513b0;
        break;
      case 8:
        puVar8 = &DAT_1403513b4;
        break;
      case 9:
        puVar8 = &DAT_140351438;
        break;
      case 10:
        puVar8 = &DAT_140348cbc;
        break;
      case 0xb:
        puVar8 = &DAT_1403513b8;
        break;
      default:
        puVar8 = (undefined2 *)&DAT_1403513bc;
      }
      FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,puVar8);
      FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,&DAT_140351350);
      switch(*(undefined4 *)(*plVar9 + 0x28)) {
      case 1:
        puVar8 = &DAT_1403513c0;
        break;
      case 2:
        puVar8 = &DAT_1403513c8;
        break;
      case 3:
        puVar8 = &DAT_1403513d0;
        break;
      case 4:
        puVar8 = &DAT_1403513d8;
        break;
      case 5:
        puVar8 = &DAT_1403513e0;
        break;
      case 6:
        puVar8 = &DAT_1403513e8;
        break;
      default:
        puVar8 = (undefined2 *)&DAT_1403513f0;
      }
      FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,puVar8);
      FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,&DAT_140351350);
      switch(*(undefined4 *)(*plVar9 + 0x2c)) {
      case 1:
        puVar8 = &DAT_1403513f4;
        break;
      case 2:
        puVar8 = &DAT_140348ce8;
        break;
      case 3:
        puVar8 = &DAT_140348d04;
        break;
      case 4:
        puVar8 = &DAT_140348cbc;
        break;
      case 5:
        puVar8 = &DAT_140348cd0;
        break;
      case 6:
        puVar8 = &DAT_140348cd4;
        break;
      case 7:
        puVar8 = &DAT_1403513f8;
        break;
      case 8:
        puVar8 = &DAT_140351400;
        break;
      case 9:
        puVar8 = &DAT_140351408;
        break;
      case 10:
        puVar8 = &DAT_140351410;
        break;
      case 0xb:
        puVar8 = &DAT_140348cc0;
        break;
      case 0xc:
        puVar8 = &DAT_140348cc8;
        break;
      case 0xd:
        puVar8 = &DAT_140348cd8;
        break;
      case 0xe:
        puVar8 = &DAT_140348ce0;
        break;
      default:
        puVar8 = (undefined2 *)&DAT_1403513f0;
      }
      FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,puVar8);
      FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,&DAT_140351350);
      iVar2 = *(int *)(*plVar9 + 0x30);
      if (iVar2 == 1) {
        puVar8 = &DAT_140351418;
      }
      else if (iVar2 == 2) {
        puVar8 = &DAT_140351420;
      }
      else if (iVar2 == 4) {
        puVar8 = &DAT_140351428;
      }
      else if (iVar2 == 5) {
        puVar8 = &DAT_140351430;
      }
      else {
        puVar8 = (undefined2 *)&DAT_1403513f0;
      }
      FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,puVar8);
      FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,&DAT_140351350);
      uVar7 = FUN_140056f10(*(longlong *)(param_1 + 0x18) + 0x10,*(undefined4 *)(*plVar9 + 0x4c));
      uVar7 = FUN_140058700(uVar7,&DAT_140351350);
      uVar7 = FUN_140056f10(uVar7,*(undefined4 *)(*plVar9 + 0x38));
      uVar7 = FUN_140058700(uVar7,&DAT_140351350);
      uVar7 = FUN_140056f10(uVar7,*(undefined4 *)(*plVar9 + 0x3c));
      uVar7 = FUN_140058700(uVar7,&DAT_140351350);
      uVar7 = FUN_140056cf0(uVar7,(double)*(int *)(*plVar9 + 0x40) / dVar5);
      uVar7 = FUN_140058700(uVar7,&DAT_140351350);
      uVar7 = FUN_140056f10(uVar7,*(undefined4 *)(*plVar9 + 0x50));
      uVar7 = FUN_140058700(uVar7,&DAT_140351350);
      uVar7 = FUN_140056f10(uVar7,*(undefined4 *)(*plVar9 + 0x34));
      uVar7 = FUN_140058700(uVar7,&DAT_140351350);
      FUN_140056f10(uVar7,*(undefined4 *)(*plVar9 + 0x44));
      FUN_1400589c0(*(longlong *)(param_1 + 0x18) + 0x10);
      FUN_140056750(param_1,param_2 + 1,*plVar9 + 0x58);
      plVar9 = plVar9 + 2;
    } while (plVar9 != plVar3);
  }
  return;
}


=== FUN_1400589c0 1400589c0

longlong * FUN_1400589c0(longlong *param_1)

{
  undefined2 uVar1;
  longlong *plVar2;
  undefined8 *puVar3;
  undefined1 local_18 [8];
  longlong *local_10;
  
  local_10 = *(longlong **)
              (*(longlong *)((longlong)*(int *)(*param_1 + 4) + 0x40 + (longlong)param_1) + 8);
  (**(code **)(*local_10 + 8))();
  plVar2 = (longlong *)FUN_1400469d0(local_18);
  uVar1 = (**(code **)(*plVar2 + 0x60))(plVar2,10);
  if (local_10 != (longlong *)0x0) {
    puVar3 = (undefined8 *)(**(code **)(*local_10 + 0x10))();
    if (puVar3 != (undefined8 *)0x0) {
      (**(code **)*puVar3)(puVar3,1);
    }
  }
  FUN_140059960(param_1,uVar1);
  FUN_140033990(param_1);
  return param_1;
}


=== FUN_140056cf0 140056cf0

longlong * FUN_140056cf0(longlong *param_1,undefined8 param_2)

{
  int iVar1;
  char cVar2;
  longlong *plVar3;
  undefined8 *puVar4;
  undefined8 uVar5;
  uint uVar6;
  char *pcVar7;
  uint uVar8;
  longlong lVar9;
  bool bVar10;
  uint local_78 [2];
  longlong *plStack_70;
  char local_68 [16];
  undefined1 local_58 [64];
  
  uVar8 = 0;
  plVar3 = *(longlong **)((longlong)*(int *)(*param_1 + 4) + 0x48 + (longlong)param_1);
  if (plVar3 != (longlong *)0x0) {
    (**(code **)(*plVar3 + 8))();
  }
  lVar9 = *param_1;
  if (*(int *)((longlong)*(int *)(lVar9 + 4) + 0x10 + (longlong)param_1) == 0) {
    plVar3 = *(longlong **)((longlong)*(int *)(lVar9 + 4) + 0x50 + (longlong)param_1);
    if ((plVar3 == (longlong *)0x0) || (plVar3 == param_1)) {
      bVar10 = true;
    }
    else {
      FUN_140033990(plVar3);
      lVar9 = *param_1;
      bVar10 = *(int *)((longlong)*(int *)(lVar9 + 4) + 0x10 + (longlong)param_1) == 0;
    }
  }
  else {
    bVar10 = false;
  }
  if (bVar10) {
    plStack_70 = *(longlong **)
                  (*(longlong *)((longlong)*(int *)(lVar9 + 4) + 0x40 + (longlong)param_1) + 8);
    (**(code **)(*plStack_70 + 8))();
    plVar3 = (longlong *)FUN_140058a50(local_78);
    if ((plStack_70 != (longlong *)0x0) &&
       (puVar4 = (undefined8 *)(**(code **)(*plStack_70 + 0x10))(), puVar4 != (undefined8 *)0x0)) {
      (**(code **)*puVar4)(puVar4,1);
    }
    lVar9 = (longlong)*(int *)(*param_1 + 4) + (longlong)param_1;
    plStack_70 = *(longlong **)(lVar9 + 0x48);
    local_78[0] = local_78[0] & 0xffffff00;
    (**(code **)(*plVar3 + 0x28))
              (plVar3,local_68,local_78,lVar9,*(undefined2 *)(lVar9 + 0x58),param_2);
    uVar8 = 0;
    if (local_68[0] != '\0') {
      uVar8 = 4;
    }
  }
  iVar1 = *(int *)(*param_1 + 4);
  uVar6 = 4;
  if (*(longlong *)((longlong)param_1 + (longlong)iVar1 + 0x48) != 0) {
    uVar6 = 0;
  }
  uVar6 = uVar6 | uVar8 | *(uint *)((longlong)param_1 + (longlong)iVar1 + 0x10) & 0x17;
  *(uint *)((longlong)param_1 + (longlong)iVar1 + 0x10) = uVar6;
  uVar6 = uVar6 & *(uint *)((longlong)param_1 + (longlong)iVar1 + 0x14);
  if (uVar6 != 0) {
    if ((uVar6 & 4) == 0) {
      pcVar7 = "ios_base::failbit set";
      if ((uVar6 & 2) == 0) {
        pcVar7 = "ios_base::eofbit set";
      }
    }
    else {
      pcVar7 = "ios_base::badbit set";
    }
    uVar5 = FUN_140038c40(local_68,1);
    FUN_140038a90(local_58,pcVar7,uVar5);
                    /* WARNING: Subroutine does not return */
    FUN_14029eaf4(local_58,&DAT_1403ea6f8);
  }
  cVar2 = __uncaught_exception();
  if (cVar2 == '\0') {
    FUN_140033af0(param_1);
  }
  plVar3 = *(longlong **)((longlong)*(int *)(*param_1 + 4) + 0x48 + (longlong)param_1);
  if (plVar3 != (longlong *)0x0) {
    (**(code **)(*plVar3 + 0x10))();
  }
  return param_1;
}


=== FUN_140056f10 140056f10

longlong * FUN_140056f10(longlong *param_1,undefined4 param_2)

{
  int iVar1;
  char cVar2;
  longlong *plVar3;
  undefined8 *puVar4;
  undefined8 uVar5;
  uint uVar6;
  char *pcVar7;
  uint uVar8;
  longlong lVar9;
  bool bVar10;
  uint local_78 [2];
  longlong *plStack_70;
  char local_68 [16];
  undefined1 local_58 [48];
  
  uVar8 = 0;
  plVar3 = *(longlong **)((longlong)*(int *)(*param_1 + 4) + 0x48 + (longlong)param_1);
  if (plVar3 != (longlong *)0x0) {
    (**(code **)(*plVar3 + 8))();
  }
  lVar9 = *param_1;
  if (*(int *)((longlong)*(int *)(lVar9 + 4) + 0x10 + (longlong)param_1) == 0) {
    plVar3 = *(longlong **)((longlong)*(int *)(lVar9 + 4) + 0x50 + (longlong)param_1);
    if ((plVar3 == (longlong *)0x0) || (plVar3 == param_1)) {
      bVar10 = true;
    }
    else {
      FUN_140033990(plVar3);
      lVar9 = *param_1;
      bVar10 = *(int *)((longlong)*(int *)(lVar9 + 4) + 0x10 + (longlong)param_1) == 0;
    }
  }
  else {
    bVar10 = false;
  }
  if (bVar10) {
    plStack_70 = *(longlong **)
                  (*(longlong *)((longlong)*(int *)(lVar9 + 4) + 0x40 + (longlong)param_1) + 8);
    (**(code **)(*plStack_70 + 8))();
    plVar3 = (longlong *)FUN_140058a50(local_78);
    if ((plStack_70 != (longlong *)0x0) &&
       (puVar4 = (undefined8 *)(**(code **)(*plStack_70 + 0x10))(), puVar4 != (undefined8 *)0x0)) {
      (**(code **)*puVar4)(puVar4,1);
    }
    lVar9 = (longlong)*(int *)(*param_1 + 4) + (longlong)param_1;
    plStack_70 = *(longlong **)(lVar9 + 0x48);
    local_78[0] = local_78[0] & 0xffffff00;
    (**(code **)(*plVar3 + 0x48))
              (plVar3,local_68,local_78,lVar9,*(undefined2 *)(lVar9 + 0x58),param_2);
    uVar8 = 0;
    if (local_68[0] != '\0') {
      uVar8 = 4;
    }
  }
  iVar1 = *(int *)(*param_1 + 4);
  uVar6 = 4;
  if (*(longlong *)((longlong)param_1 + (longlong)iVar1 + 0x48) != 0) {
    uVar6 = 0;
  }
  uVar6 = uVar6 | uVar8 | *(uint *)((longlong)param_1 + (longlong)iVar1 + 0x10) & 0x17;
  *(uint *)((longlong)param_1 + (longlong)iVar1 + 0x10) = uVar6;
  uVar6 = uVar6 & *(uint *)((longlong)param_1 + (longlong)iVar1 + 0x14);
  if (uVar6 != 0) {
    if ((uVar6 & 4) == 0) {
      pcVar7 = "ios_base::failbit set";
      if ((uVar6 & 2) == 0) {
        pcVar7 = "ios_base::eofbit set";
      }
    }
    else {
      pcVar7 = "ios_base::badbit set";
    }
    uVar5 = FUN_140038c40(local_68,1);
    FUN_140038a90(local_58,pcVar7,uVar5);
                    /* WARNING: Subroutine does not return */
    FUN_14029eaf4(local_58,&DAT_1403ea6f8);
  }
  cVar2 = __uncaught_exception();
  if (cVar2 == '\0') {
    FUN_140033af0(param_1);
  }
  plVar3 = *(longlong **)((longlong)*(int *)(*param_1 + 4) + 0x48 + (longlong)param_1);
  if (plVar3 != (longlong *)0x0) {
    (**(code **)(*plVar3 + 0x10))();
  }
  return param_1;
}


=== FUN_1400f20cc 1400f20cc

undefined8 * FUN_1400f20cc(undefined8 *param_1,undefined8 param_2)

{
  param_1[1] = param_2;
  *param_1 = &LAB_1400f20e0;
  return param_1;
}


